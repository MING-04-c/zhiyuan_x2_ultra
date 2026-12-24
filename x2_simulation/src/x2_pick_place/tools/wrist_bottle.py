"""Right D405 bottle measurement and replay. Optical coordinates in metres."""
import argparse
from collections import deque
from pathlib import Path
import sys
import threading
import time
import xml.etree.ElementTree as ET

import cv2
import numpy as np
from scipy.optimize import least_squares
from scipy.spatial.transform import Rotation

from grasp_geometry import camera, rigid
from wrist_mount import wrist_from_optical

ROOT = Path(__file__).resolve().parents[3]
ROBOT = ROOT / 'sim_mujoco/configuration/robot/x2_urdf_v1.4/X2-Ultra_omnipicker.urdf'
sys.path.insert(0, str(ROOT / 'src/x2_wrist_cameras'))
from x2_wrist_cameras.snapshot import CAMERAS


def wrist_from_gripper():
    origin = ET.parse(ROBOT).find("joint[@name='R_omnipicker_joint']/origin")
    pose = np.eye(4)
    pose[:3, :3] = Rotation.from_euler('xyz', np.fromstring(origin.get('rpy'), sep=' ')).as_matrix()
    pose[:3, 3] = np.fromstring(origin.get('xyz'), sep=' ')
    return pose


def nominal_tcp():
    pose = wrist_from_gripper()
    pose[:3, 3] += .135 * pose[:3, 2]
    return np.linalg.solve(pose, wrist_from_optical())


def blue_mask(image):
    return cv2.inRange(cv2.cvtColor(image, cv2.COLOR_BGR2HSV), (90, 65, 45), (125, 255, 255))


def label_box(image, selection=None):
    if selection is not None:
        col, row = selection
        # Keep the measurement area independent of distant blue objects.
        dx = max(12, image.shape[1] // 30)
        dy = max(7, image.shape[0] // 40)
        if not (dx <= col < image.shape[1]-dx and dy <= row < image.shape[0]-dy):
            raise ValueError('点选位置太靠近画面边缘')
        roi = image[row-dy:row+dy+1, col-dx:col+dx+1]
        ink = cv2.inRange(cv2.cvtColor(roi, cv2.COLOR_BGR2HSV), (90, 135, 45), (125, 255, 255))
        if np.mean(ink > 0) < .25:
            raise ValueError('点击处蓝色不足，请重选“乌龙茶”蓝底中间')
        return col-dx, row-dy, 2*dx+1, 2*dy+1
    blue = blue_mask(image)
    joined = cv2.morphologyEx(blue, cv2.MORPH_CLOSE, np.ones((5, 7), np.uint8))
    stats = cv2.connectedComponentsWithStats(joined)[2][1:]
    boxes = [(left, top, width, height) for left, top, width, height, area in stats
             if area >= 100 and width >= 12 and height >= 6 and width >= height and width < image.shape[1] * .6]
    if len(boxes) != 1:
        raise ValueError(f'蓝标候选 {len(boxes)} 个，请点选蓝标')
    return boxes[0]


class CylinderFitError(ValueError):
    pass


def fit_body(points, seed, radius, *, selected=False):
    def geometry(params):
        center = np.array([params[0], seed[1], params[1]])
        axis = np.array([params[2], 1., params[3]])
        return center, axis / np.linalg.norm(axis)

    def residual(params):
        center, axis = geometry(params)
        delta = points - center
        radial = delta - (delta @ axis)[:, None] * axis
        return np.linalg.norm(radial, axis=1) - radius

    initial = [seed[0], seed[2] + radius, 0., 0.]
    slope = 1.15 if selected else .8
    result = least_squares(residual, initial, loss='soft_l1', f_scale=.002,
                           bounds=([-np.inf, 0., -slope, -slope], [np.inf, 1., slope, slope]),
                           max_nfev=65 if selected else 40)
    center, axis = geometry(result.x)
    center += axis * ((seed - center) @ axis)
    tolerance, minimum = (.005, .55) if selected else (.003, .72)
    good = abs(result.fun) < tolerance
    if not result.success or result.active_mask.any():
        raise CylinderFitError('圆柱轴向求解超限')
    if good.mean() < minimum:
        raise CylinderFitError(f'圆柱拟合内点不足 {good.mean():.0%}，要求 {minimum:.0%}')
    forward = center - axis * (center @ axis)
    forward /= np.linalg.norm(forward)
    delta = points[good] - center
    across = delta @ np.cross(axis, forward)
    near = abs(across) < .22 * radius
    edges = abs(across) > .65 * radius
    if (np.percentile(across, 5) > -.65 * radius or np.percentile(across, 95) < .65 * radius
            or near.sum() < 10 or np.ptp(delta @ axis) < .5 * radius):
        raise ValueError('可见瓶壁不足')
    depth = delta @ forward
    if np.median(depth[near]) > -.85 * radius or np.median(depth[edges]) - np.median(depth[near]) < .14 * radius:
        raise ValueError('深度不支持弧形瓶壁')
    return center, axis


def pixel(point, intrinsic):
    if point[2] <= 0:
        raise ValueError('投影点位于镜头后方')
    projected = intrinsic @ point
    return tuple(np.rint(projected[:2] / projected[2]).astype(int))


def measure(frame, view, intrinsic, report):
    radius = float(frame['diameter_mm']) / 2000
    left, top, width, height = label_box(frame['image'], frame.get('selection'))
    cv2.rectangle(view, (left, top), (left + width, top + height), (0, 220, 255), 2)
    xyz = frame['xyz']
    patch = xyz[top:top+height, left:left+width]
    valid = np.isfinite(patch).all(axis=2) & (patch[:, :, 2] > 0)
    report['valid'] = float(valid.mean())
    if valid.mean() < .6:
        raise ValueError('蓝标有效深度不足')
    seed = np.median(patch[valid], axis=0)
    if not .07 <= seed[2] <= .5 or np.median(abs(patch[valid, 2] - seed[2])) > .4 * radius:
        raise ValueError('蓝标深度超范围或分散')
    extent = int(np.ceil(1.6 * radius * intrinsic[0, 0] / seed[2]))
    col, row = left + width // 2, top + height // 2
    # Exclude the shoulder, fingers and background around a selected label.
    half_width = int(.69 * extent) if frame.get('selection') is not None else extent
    region = xyz[max(0, row-extent//2):row+extent//2, max(0, col-half_width):col+half_width]
    # Suppress isolated depth spikes without mixing foreground and background.
    if frame.get('selection') is not None:
        z = region[:, :, 2].astype(np.float32)
        median = cv2.medianBlur(np.nan_to_num(z), 3)
        points = region[abs(z - median) <= .005]
    else:
        points = region.reshape(-1, 3)
    points = points[np.isfinite(points).all(axis=1) & (abs(points[:, 2] - seed[2]) < .85 * radius)]
    if len(points) < 100:
        raise ValueError('瓶壁深度点不足')
    selected = frame.get('selection') is not None
    sample = points[::max(1, len(points)//1200)].astype(float)
    center, axis = fit_body(sample, seed, radius, selected=selected)
    # A tilted view puts background and unlabelled wall inside the bounding box.
    blue = blue_mask(frame['image'][top:top+height, left:left+width]) > 0
    label = patch[valid & blue] - center
    along = label @ axis
    radial = np.linalg.norm(label - along[:, None] * axis, axis=1)
    heights = along[abs(radial - radius) < (.005 if selected else .003)]
    if len(heights) < max(30, .6 * blue.sum()):
        raise ValueError('蓝标与拟合瓶壁不一致')
    center += axis * np.median(heights)
    if 'torso_from_tcp' in frame:
        torso_from_optical = rigid(frame['torso_from_tcp']) @ rigid(frame['tcp_from_optical'])
        vertical = torso_from_optical[2, :3] @ axis
        if abs(vertical) < .9:
            raise ValueError('拟合瓶轴偏离躯干竖直方向')
        if vertical < 0:
            axis = -axis
    target = center - float(frame['down_mm']) / 1000 * axis
    cv2.line(view, pixel(target - radius * axis, intrinsic), pixel(target + radius * axis, intrinsic),
             (0, 255, 120), 2)
    cv2.circle(view, pixel(target, intrinsic), 6, (0, 255, 120), -1)
    return target


def analyze(frame, history):
    if str(frame['serial']) != CAMERAS['right']:
        raise ValueError('需要右腕 D405 录制数据')
    view = frame['image'].copy()
    intrinsic = camera(frame['k'], view.shape[:2])
    transform = rigid(frame['tcp_from_optical'])
    tcp = -transform[:3, :3].T @ transform[:3, 3]
    depth = frame['xyz'][:, :, 2]
    view[~np.isfinite(depth) | (depth <= 0)] = (110, 0, 165)
    report = {}
    stamp = int(frame['stamp_ns'])
    selection = tuple(frame.get('selection', ()))
    if history and (selection != history[-1][2] or not 0 < stamp - history[-1][0] <= 700_000_000):
        history.clear()
    valid_time = False
    try:
        if not 0 <= float(frame['skew_ms']) <= 15 or not 0 <= float(frame['age_ms']) < 700:
            raise ValueError('帧时间异常')
        valid_time = True
        target = measure(frame, view, intrinsic, report)
        if history and np.linalg.norm(target - history[-1][1]) > .008:
            history.clear()
        history.append((stamp, target, selection))
        recent = np.stack([entry[1] for entry in history])
        required = 2 if selection else 3
        if len(history) < required or np.max(np.ptp(recent, axis=0)) > .008:
            report['status'] = f'等待稳定测量 {len(history)}/{required}'
        else:
            point = np.median(recent, axis=0)
            report.update(status='点选稳定' if selection else '三帧稳定', optical_mm=point * 1000,
                          error_mm=(transform[:3, :3] @ point + transform[:3, 3]) * 1000)
            if 'torso_from_tcp' in frame:
                torso = rigid(frame['torso_from_tcp'])
                report['torso_mm'] = torso[:3, :3] @ report['error_mm'] + torso[:3, 3] * 1000
    except ValueError as exc:
        # Retain one recent reference after a fit miss or a stable track.
        # The failed frame itself cannot enable a step.
        if (valid_time and selection and history
                and (isinstance(exc, CylinderFitError) or len(history) >= 2)
                and stamp - history[-1][0] <= 500_000_000):
            while len(history) > 1:
                history.popleft()
            report['status'] = f'{exc} · 等待新帧'
        else:
            history.clear()
            report['status'] = str(exc)
    if tcp[2] > 0:
        col, row = pixel(tcp, intrinsic)
        if 0 <= col < view.shape[1] and 0 <= row < view.shape[0]:
            cv2.drawMarker(view, (col, row), (255, 255, 0), cv2.MARKER_CROSS, 28, 2)
            report['tcp_visible'] = True
    if selection:
        cv2.circle(view, selection, 10, (0, 140, 255), 2)
    return cv2.rotate(view, cv2.ROTATE_180), report


def describe(frame, report):
    visibility = '青色十字' if report.get('tcp_visible') else '视野外'
    quality = f"{report['valid']:.0%}" if 'valid' in report else '—'
    lines = [f"{report['status']}    蓝标有效深度 {quality}    TCP {visibility}    紫色为无效深度",
             f"外参 {frame['source']}    直径 {frame['diameter_mm']} mm    蓝标下移 {frame['down_mm']} mm",
             f"{frame.get('fps', 0):.1f} FPS    延迟 {frame['age_ms']:.0f} ms    彩深差 {frame['skew_ms']:.1f} ms    时钟 ±{frame['clock_error_ns']/1e6:.1f} ms"]
    for key, name in [('optical_mm', '光学系'), ('error_mm', '目标相对 TCP'), ('torso_mm', '躯干系')]:
        values = '  '.join(f'{value:+.1f}' for value in report[key]) if key in report else '—'
        lines.append(f'{name} XYZ (mm)    {values}')
    return '\n'.join(lines)


def replay(folder):
    files = sorted(folder.glob('*.npz'))
    if not files:
        raise ValueError('未找到腕部录制帧')
    for path in files:
        with np.load(path, allow_pickle=False) as data:
            yield dict(data)


def live(args, stop, children, selection, overrides):
    from preview import PreviewDiagnostics, read_stream, wrist_command
    worker, command = wrist_command(args.host, [CAMERAS['right']], True)
    if args.pc2_sdk:
        import shlex
        command[-1] = shlex.join(['env', 'PYTHONPATH=' + args.pc2_sdk]) + ' ' + command[-1]
    metrics, status = {}, {}
    state = dict(metric=metrics, diagnostics=PreviewDiagnostics(ROOT / 'log'))
    settings = dict(tcp_from_optical=nominal_tcp(), source='未标定 · 安装草图 + 135 mm',
                    diameter_mm=args.diameter_mm, down_mm=args.down_mm)
    if args.record and args.record.exists():
        raise ValueError('录制目录已存在，请指定新目录')
    reader = threading.Thread(target=read_stream, daemon=True,
                              args=(command, ['right'], {}, status, stop, children, state, worker))
    reader.start()
    last = 0
    stamps = deque(maxlen=12)
    while reader.is_alive():
        frame = metrics.get('right')
        if frame and 'xyz' not in frame:
            raise RuntimeError('PC2 仅返回彩色图，请检查 pyrealsense2')
        if not frame:
            yield status.get('right', '等待右腕 RGB-D 和 PC2 时钟同步')
            continue
        stamp = frame['stamp_ns']
        age = (time.time_ns() - stamp) / 1e6
        if stamp <= last:
            yield '腕帧过期' if age >= 700 or stamp < last else None
            continue
        sample = dict(frame, age_ms=age, **settings, **selection)
        stamps.append(stamp)
        if len(stamps) > 1:
            sample['fps'] = (len(stamps)-1)*1e9/(stamp-stamps[0])
        sample.update(overrides)
        if args.record:
            if not last:
                args.record.mkdir(parents=True, exist_ok=False)
            path = args.record / f'{stamp}.npz'
            with path.with_suffix('.tmp').open('wb') as output:
                np.savez_compressed(output, **sample)
            path.with_suffix('.tmp').rename(path)
        last = stamp
        yield sample
    raise RuntimeError(status.get('right', 'PC2 连接结束'))


def run(args):
    stop, children = threading.Event(), []
    history = deque(maxlen=3)
    overrides = {}
    if args.tcp_from_optical:
        overrides.update(tcp_from_optical=rigid(np.loadtxt(args.tcp_from_optical)), source=args.tcp_from_optical.name)
    if args.torso_from_tcp:
        overrides.update(torso_from_tcp=rigid(np.loadtxt(args.torso_from_tcp)))
    selection = {}
    frames = replay(args.replay) if args.replay else live(args, stop, children, selection, overrides)
    last_reason = None
    review = None
    panel = None
    if not args.headless:
        import tkinter as tk
        window = tk.Tk()
        window.title(('右腕单步对位' if args.step else '右腕瓶身测量 · 只读') + (' · 回放' if args.replay else ''))
        window.protocol('WM_DELETE_WINDOW', stop.set)
        window.bind('<Escape>', lambda event: stop.set())
        picture = tk.Label(window, borderwidth=0, highlightthickness=0)
        picture.pack()
        if not args.replay:
            def select(event):
                if review:
                    review.samples.clear()
                if panel:
                    if panel.worker or panel.before is not None:
                        return
                    panel.reset()
                history.clear()
                if event.num == 3:
                    selection.clear()
                    return
                selection['selection'] = (picture.winfo_width() - 1 - event.x, picture.winfo_height() - 1 - event.y)

            picture.bind('<Button-1>', select)
            picture.bind('<Button-3>', select)
        info = tk.Label(window, justify='left', anchor='w', padx=14, pady=10)
        info.pack(fill='x')
        if args.review:
            from torso_review import Review
            review = Review()
            note = tk.Label(window)
            note.pack()
            tk.Button(window, text='只读联合检查 · 打开 RViz', command=review.start).pack()
        if args.step:
            from wrist_step import StepPanel
            panel = StepPanel(window, overrides['tcp_from_optical'], history)
    try:
        for frame in frames:
            report = {}
            if isinstance(frame, str):
                history.clear()
                picture.configure(image='')
                info.configure(text=frame)
            elif frame is not None:
                if args.replay:
                    if args.tcp_from_optical:
                        frame.pop('torso_from_tcp', None)
                    frame.update(overrides)
                view, report = analyze(frame, history)
                if panel and 'selection' not in frame:
                    report['status'] = '请左键点击瓶身“乌龙茶”蓝底中央'
                if panel and 'selection' in frame and 'error_mm' not in report:
                    if report['status'] != last_reason:
                        print('右腕测量 ·', report['status'], flush=True)
                    last_reason = report['status']
                else:
                    last_reason = None
                message = describe(frame, report)
                if args.headless:
                    print(message)
                    continue
                photo = tk.PhotoImage(data=cv2.imencode('.png', view)[1].tobytes())
                picture.configure(image=photo)
                info.configure(text=message)
            if panel:
                panel.update(frame, report)
            if review:
                if isinstance(frame, dict) and 'selection' in frame and 'error_mm' in report:
                    review.samples.append((frame, report['error_mm']))
                note.configure(text=review.status)
            window.update()
            if stop.wait(.25 if args.replay else .03):
                break
        if args.replay and not args.headless and not stop.is_set():
            window.title('右腕瓶身测量 · 回放结束')
            window.protocol('WM_DELETE_WINDOW', window.destroy)
            window.bind('<Escape>', lambda event: window.destroy())
            window.mainloop()
    finally:
        stop.set()
        if review:
            review.stop.set()
            if review.thread:
                review.thread.join()
        if panel and panel.worker:
            panel.cancel.set()
            panel.worker.join()
        for child in children.copy():
            if child.poll() is None:
                child.terminate()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--pc2-sdk', help='PC2 上 pyrealsense2 的父目录')
    parser.add_argument('--step', action='store_true', help='允许手动点击右腕横向单步')
    parser.add_argument('--host', default='agi@10.0.1.41')
    parser.add_argument('--diameter-mm', type=float)
    parser.add_argument('--down-mm', type=float, default=0.)
    parser.add_argument('--tcp-from-optical', type=Path)
    parser.add_argument('--torso-from-tcp', type=Path)
    parser.add_argument('--headless', action='store_true')
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--record', type=Path)
    mode.add_argument('--replay', type=Path)
    parser.add_argument('--review', action='store_true', help='只读头腕联合检查')
    args = parser.parse_args()
    if args.review and (args.step or args.replay or args.record or args.torso_from_tcp or not args.tcp_from_optical):
        parser.error('联合检查需要实时右腕及 TCP 外参，请单独使用 --review')
    if args.step and (args.replay or args.record or args.torso_from_tcp or not args.tcp_from_optical
                      or args.down_mm != 0 or not 50 <= (args.diameter_mm or 0) <= 80):
        parser.error('单步需要实时右腕、TCP 外参、50–80 mm 瓶径，且仅支持蓝标中心')
    if args.headless and not args.replay:
        parser.error('--headless 仅用于回放')
    if not args.replay and (not args.diameter_mm or not 0 < args.diameter_mm < 500 or not np.isfinite(args.down_mm)):
        parser.error('请用 --diameter-mm 指定实测瓶径，并检查 --down-mm')
    try:
        run(args)
    except (OSError, RuntimeError, KeyError, ValueError, cv2.error) as exc:
        parser.exit(1, f'右腕观测失败 · {exc}\n')


if __name__ == '__main__':
    main()
