"""只读采集右腕深度标定和固定支点样本。"""
import argparse
from collections import deque
import fcntl
import json
from pathlib import Path
import threading
import time

import numpy as np

from calibrate_wrist import depth_points, samples, wrist_pose
from pick_sequence import robot_clock
from wrist_bottle import CAMERAS, ROOT


def stationary_pose(states, stamp, uncertainty):
    if not 0 <= uncertainty <= 40_000_000:
        raise ValueError('时钟不确定度超限')
    window = [(t, q) for t, q in states if abs(t - stamp) <= 200_000_000]
    if not window or window[0][0] > stamp - 150_000_000 or window[-1][0] < stamp + 150_000_000:
        raise ValueError('等待曝光前后各 150 ms 的关节反馈')
    times, angles = zip(*window)
    gaps = np.diff(times)
    if np.any(gaps <= 0) or np.any(gaps > 50_000_000) or any(q is None for q in angles):
        raise ValueError('关节反馈中断、乱序或故障')
    spread = float(np.rad2deg(np.ptp(angles, axis=0)).max())
    if not np.isfinite(spread) or spread > .15:
        raise ValueError('右臂未停稳或反馈异常')
    nearest, q = min(window, key=lambda item: abs(item[0] - stamp))
    record = dict(right_rad=q, robot_stamp_ns=stamp, feedback_stamp_ns=nearest,
                  clock_error_ns=uncertainty, spread_deg=spread)
    wrist_pose(record)
    return record


def capture(metrics, status):
    import rclpy
    from aimdk_msgs.msg import JointCommandArray, JointStateArray
    from rclpy.executors import SingleThreadedExecutor
    from rclpy.qos import qos_profile_sensor_data
    from rclpy.time import Time
    from x2_pick_place.table_pose import JOINTS

    node = rclpy.create_node('x2_wrist_calibration_reader')
    executor = SingleThreadedExecutor()
    executor.add_node(node)
    states, commands = deque(maxlen=2000), deque(maxlen=2000)

    def receive(msg, queue):
        joints = {j.name: j for j in msg.joints}
        valid = all(name in joints and not getattr(joints[name], 'error_code', 0) for name in JOINTS[-7:])
        if queue is states and msg.state.value:
            valid = False
        q = [joints[name].position for name in JOINTS[-7:]] if valid else None
        queue.append((Time.from_msg(msg.header.stamp).nanoseconds, q))

    try:
        node.create_subscription(JointStateArray, '/aima/hal/joint/arm/state',
                                 lambda msg: receive(msg, states), qos_profile_sensor_data)
        node.create_subscription(JointCommandArray, '/aima/hal/joint/arm/command',
                                 lambda msg: receive(msg, commands), qos_profile_sensor_data)
        offset, uncertainty = robot_clock(node, executor, lambda: None)
        start = time.time_ns()
        deadline = time.monotonic() + 8
        pending = deque()
        last = start + 200_000_000
        reason = '等待关节反馈'
        while time.monotonic() < deadline:
            executor.spin_once(timeout_sec=.01)
            now = time.time_ns()
            if metrics is None:
                if now > last:
                    pending.append((now, uncertainty, None))
                    last = now + 100_000_000
            else:
                frame = metrics.get('right')
                if frame and 'xyz' not in frame:
                    raise ValueError('PC2 缺少右腕 XYZ 深度')
                if frame and frame['stamp_ns'] > last and 0 <= now - frame['stamp_ns'] < 700_000_000:
                    last = frame['stamp_ns']
                    pending.append((last, uncertainty + frame['clock_error_ns'], frame))
            if not pending or now - pending[0][0] < 220_000_000:
                continue
            stamp, error, frame = pending.popleft()
            try:
                record = stationary_pose(states, stamp + offset, error)
            except ValueError as exc:
                reason = str(exc)
                continue
            if commands:
                t, q = min(commands, key=lambda pair: abs(pair[0] - stamp - offset))
                if q and abs(t - stamp - offset) <= 35_000_000 and np.isfinite(q).all():
                    bias = np.rad2deg(np.subtract(q, record['right_rad']))
                    record.update(command_rad=q, command_stamp_ns=t, command_minus_actual_deg=bias.tolist())
            return record, frame
        if metrics is not None and last == start + 200_000_000:
            reason = status.get('right', '等待右腕深度')
        raise ValueError(reason)
    finally:
        executor.shutdown()
        node.destroy_node()


def save_sample(folder, group, split, record, frame):
    manifest = folder / 'poses.json'
    with (folder / '.collect.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        data = (json.loads(manifest.read_text()) if manifest.exists() else
                dict(serial=CAMERAS['right'], hand_eye=[], pivot=[]))
        if data['serial'] != CAMERAS['right']:
            raise ValueError('清单相机序列号不匹配')
        rows = data[group]
        pose = wrist_pose(record)
        for old in rows:
            previous = wrist_pose(old)
            if (np.linalg.norm(previous[:3, 3] - pose[:3, 3]) < .001 and
                    np.linalg.norm(previous[:3, :3] - pose[:3, :3]) < .01):
                raise ValueError('腕姿与已有样本过近，请换姿态')
        row = dict(record, split=split)
        if group == 'hand_eye':
            path = folder / f"{frame['stamp_ns']}.npz"
            if path.exists():
                raise ValueError('帧文件已存在')
            temp = path.with_suffix('.tmp.npz')
            try:
                np.savez_compressed(temp, **frame)
                row.update(frame=path.name, depth_points=len(depth_points(temp, None)))
                temp.replace(path)
            finally:
                temp.unlink(missing_ok=True)
        rows.append(row)
        temp = manifest.with_suffix('.tmp')
        temp.write_text(json.dumps(data, indent=2, allow_nan=False) + '\n')
        temp.replace(manifest)
        return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('folder', type=Path)
    parser.add_argument('group', choices=['hand_eye', 'pivot'])
    parser.add_argument('--host', default='agi@10.0.1.41')
    args = parser.parse_args()
    import rclpy
    args.folder.mkdir(parents=True, exist_ok=True)
    stop, children, status = threading.Event(), [], {}
    metrics = None
    rclpy.init(args=[])
    try:
        if args.group == 'hand_eye':
            from preview import PreviewDiagnostics, read_stream, wrist_command
            metrics = {}
            worker, command = wrist_command(args.host, [CAMERAS['right']], True)
            state = dict(metric=metrics, diagnostics=PreviewDiagnostics(ROOT / 'log'))
            reader = threading.Thread(target=read_stream, daemon=True,
                                      args=(command, ['right'], {}, status, stop, children, state, worker))
            reader.start()
        while True:
            split = input('停稳后输入 train 或 test 采一组，q 退出 > ').strip()
            if split == 'q':
                break
            if split not in ('train', 'test'):
                continue
            if metrics is not None and not reader.is_alive():
                parser.exit(1, 'PC2 连接已结束，请重新运行\n')
            try:
                record, frame = capture(metrics, status)
                rows = save_sample(args.folder, args.group, split, record, frame)
            except ValueError as exc:
                print('未采纳 ·', exc)
                continue
            train = sum(row['split'] == 'train' for row in rows)
            print(f"已保存 {args.group} · train {train} / test {len(rows)-train} · 关节极差 {record['spread_deg']:.3f}°")
            if 'command_minus_actual_deg' in record:
                print('目标减实测 (°) ·', np.round(record['command_minus_actual_deg'], 2))
            try:
                samples(rows)
                print('姿态数量及旋转覆盖检查通过')
            except ValueError as exc:
                print(exc)
    except (EOFError, KeyboardInterrupt):
        pass
    finally:
        stop.set()
        for child in children.copy():
            if child.poll() is None:
                child.terminate()
        rclpy.try_shutdown()


if __name__ == '__main__':
    main()
