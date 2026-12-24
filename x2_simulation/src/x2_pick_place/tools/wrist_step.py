"""Operator-triggered transverse alignment for the right wrist."""
from contextlib import contextmanager
import threading
import time
import tkinter as tk

import numpy as np

from grasp_geometry import scene_points
from plan_wrist_observation import (
    Feedback, Geometry, ObservationPath, camera_in_torso, require_ready,
    rclpy, stream, stream_duration,
)
from stereo_capture import capture
from x2_pick_place.table_pose import StaticWindow, stream_start


def correction(error):
    x, y, z = error
    if not np.isfinite(error).all() or not (70 <= z <= 160 and max(abs(x), abs(y)) <= 35):
        raise ValueError('超出横向对位范围')
    axis = int(abs(y) > abs(x))
    if abs(error[axis]) <= 3:
        raise ValueError('横向已在 ±3 mm 内')
    return axis, float(np.copysign(3., error[axis]))


@contextmanager
def robot_node():
    from rclpy.signals import SignalHandlerOptions
    rclpy.init(args=[], signal_handler_options=SignalHandlerOptions.NO)
    try:
        node = rclpy.create_node('x2_wrist_step')
        try:
            yield node
        finally:
            node.destroy_node()
    finally:
        rclpy.try_shutdown()


class TargetUnavailable(ValueError):
    pass


class StepPanel:
    def __init__(self, window, mount, history):
        self.mount = mount
        self.history = history
        self.cancel = threading.Event()
        self.worker = self.latest = self.before = None
        self.after = 0
        self.count = 0
        self.locked = False
        self.note = tk.Label(window, text='左键选蓝标 · 右键清除 · 点击执行才移动 3 mm')
        self.note.pack()
        self.button = tk.Button(window, text='单步', state='disabled', command=self.start)
        self.button.pack(side='left')
        tk.Button(window, text='停止发送', command=self.stop).pack(side='right')

    def stop(self):
        self.cancel.set()
        self.locked = True
        self.button.configure(state='disabled')
        self.note.configure(text='已请求停止 · 重新打开窗口后方可继续')

    def reset(self):
        self.latest = None
        self.history.clear()
        self.button.configure(state='disabled')

    def fresh(self):
        sample = self.latest
        if sample is None or not 0 <= time.time_ns() - sample[0] < 650_000_000:
            raise TargetUnavailable('等待新鲜稳定的点选目标')
        return sample[1]

    def update(self, frame, report):
        if self.worker and not self.worker.is_alive():
            self.worker = None
            self.reset()
            self.after = time.time_ns() + 250_000_000
            if self.retry and not self.cancel.is_set():
                self.before = None
                self.note.configure(text='准备时目标丢失，恢复后可重新点击')
            elif self.failure or self.cancel.is_set():
                self.locked = True
                self.note.configure(text=self.failure or '已停止')
            else:
                self.count += 1
                self.note.configure(text='已结束发送，等待动作后两帧复测')
            return
        if self.locked:
            return
        if frame is not None:
            self.latest = None
            if isinstance(frame, dict) and 'selection' in frame and 'error_mm' in report:
                if self.history and self.history[0][0] > self.after:
                    self.latest = (frame['stamp_ns'], report['error_mm'])
        if self.worker:
            return
        self.button.configure(state='disabled')
        try:
            error = self.fresh()
            if self.before is not None:
                axis, _ = correction(self.before)
                old, new = self.before[axis], error[axis]
                improved = abs(old) - abs(new) >= 1 and np.linalg.norm(error-self.before) < 9
                self.before = None
                status = '误差减小' if improved else '未确认收敛，已锁定'
                self.note.configure(text=f'复测 TCP {"XY"[axis]} {old:+.1f} → {new:+.1f} mm · {status}')
                if not improved or self.count >= 5:
                    self.locked = True
                    self.button.configure(text='本轮结束')
                    return
            axis, amount = correction(error)
            self.button.configure(text=f'执行单步 TCP {"XY"[axis]} {amount:+.0f} mm', state='normal')
        except ValueError as exc:
            self.button.configure(text=str(exc) if self.latest else '等待选中瓶身并稳定两帧')

    def start(self):
        if self.worker or self.locked:
            return
        try:
            current = self.fresh()
            correction(current)
            self.before = current
        except ValueError:
            return
        self.retry = False
        self.started = False
        self.failure = ''
        self.button.configure(state='disabled')
        self.note.configure(text='检查双目场景、关节与路径，随后执行一次')
        self.worker = threading.Thread(target=self.run)
        self.worker.start()

    def check(self):
        if self.cancel.is_set():
            raise ValueError('已停止')
        current = self.fresh()
        if np.linalg.norm(current - self.before) > 8:
            raise ValueError('视觉目标跳变，已停止')
        return current

    def run(self):
        try:
            with robot_node() as node:
                self.execute(node)
        except Exception as exc:
            self.retry = isinstance(exc, TargetUnavailable) and not self.started
            self.failure = f'单步中止 · {exc}'
            print(self.failure, flush=True)

    def execute(self, node):
        geo = Geometry()
        fb = Feedback(node)
        scene = capture(node)
        stamp = scene['rgb_ns']
        window = StaticWindow()
        deadline = time.monotonic() + 4
        reason = '等待 URS'
        while time.monotonic() < deadline:
            rclpy.spin_once(node, timeout_sec=.02)
            try:
                self.check()
            except TargetUnavailable as exc:
                reason = exc
                continue
            try:
                q, grip = require_ready(node, fb, stamp)
                window.validate(fb, q, check_gap=False)
                break
            except ValueError as exc:
                reason = str(exc)
        else:
            if isinstance(reason, TargetUnavailable):
                raise reason
            raise ValueError(reason)
        wrist = camera_in_torso(geo, q, 1, np.eye(4))
        captured = scene['torso_from_right_wrist']
        if (np.linalg.norm(wrist[:3, 3]-captured[:3, 3]) > .008 or
                np.linalg.norm(wrist[:3, :3]-captured[:3, :3]) > .05):
            raise ValueError('右腕已离开双目采图姿态')
        bias = stream_start(q, fb.drive(), geo) - q
        axis, amount = correction(self.before)
        origin, rotation = geo.pose(q, 1)
        goal = geo.translate(q, 1, rotation[:, axis] * amount / 1000, bias)
        tcp = np.eye(4)
        tcp[:3, :3] = rotation
        tcp[:3, 3] = origin + .135 * rotation[:, 2]
        camera = np.linalg.solve(wrist, tcp @ self.mount)
        path = ObservationPath(q, 1, scene_points(scene), camera, grip)
        path.check(q, goal, 1)
        # Wait for a current observation while keeping the ROS queue drained.
        deadline = time.monotonic() + 1.
        while True:
            for _ in range(40):
                rclpy.spin_once(node, timeout_sec=.002)
            try:
                self.check()
                break
            except TargetUnavailable:
                if time.monotonic() >= deadline:
                    raise
        now, _ = require_ready(node, fb, stamp)
        if np.max(abs(now-q)) > np.deg2rad(.3):
            raise ValueError('规划期间姿态变化')

        def guard(actual, desired):
            current = self.check()
            if np.array_equal(desired, q) and correction(current) != (axis, amount):
                raise ValueError('目标方向已变化')
            if np.max(abs(actual-desired)) > np.deg2rad(1.):
                raise ValueError('实测偏离本次增量轨迹')
            position, rot = geo.pose(actual, 1)
            if np.linalg.norm(position + .135 * rot[:, 2] - tcp[:3, 3]) > .008:
                raise ValueError('实测 TCP 位移超过 8 mm')
            self.started = True

        stream(node, fb, geo, q, [goal], [stream_duration(q, goal, 5)], grip,
               bias, 1, None, camera, None, step_guard=guard)
