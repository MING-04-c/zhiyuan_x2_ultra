"""Fixed-orientation right-arm alignment from settled wrist measurements, in mm."""
import numpy as np

from grasp_geometry import rigid


class BottleServo:
    def __init__(self, axis=None):
        self.axis = axis
        self.phase = 'align'
        self.last_stamp = -1
        self.last_target = None
        self.last_move = None
        self.stalled = 0
        self.travel = 0.
        self.lift_start = None
        self.opening = None

    def move(self, axis, distance, error):
        step = np.zeros(3)
        step[axis] = np.clip(distance, -4., 4.)
        self.travel += abs(step[axis])
        if self.travel > 150:
            raise ValueError('累计位移超过 150 mm')
        if self.phase != 'lift':
            self.last_move = (axis, abs(error[axis]))
        return step

    def update(self, stamp, report, torso_from_tcp, gap_mm, diameter_mm):
        """Consume one new, settled three-frame observation per simulated action."""
        if self.phase in ('done', 'aligned', 'stopped'):
            raise ValueError('本轮已结束')
        try:
            return self.decide(stamp, report, torso_from_tcp, gap_mm, diameter_mm)
        except ValueError:
            self.phase = 'stopped'
            raise

    def decide(self, stamp, report, torso_from_tcp, gap_mm, diameter_mm):
        if stamp <= self.last_stamp or 'error_mm' not in report:
            raise ValueError('缺少新的稳定腕帧 · ' + report.get('status', ''))
        self.last_stamp = stamp
        pose = rigid(torso_from_tcp)
        tcp = pose[:3, 3] * 1000
        error = pose[:3, :3] @ report['error_mm']
        target = tcp + error
        if not np.isfinite([*error, gap_mm, diameter_mm]).all() or diameter_mm <= 0:
            raise ValueError('视觉或夹爪反馈无效')
        if self.phase in ('close', 'lift'):
            if abs(gap_mm - diameter_mm) > 5:
                raise ValueError('闭爪间距与瓶径不符')
            if self.phase == 'close':
                self.lift_start = tcp, self.last_target
                self.opening = gap_mm
                self.phase = 'lift'
            start, bottle = self.lift_start
            raised = tcp - start
            if abs(self.opening - gap_mm) > 2 or np.linalg.norm(target - bottle - raised) > 4:
                raise ValueError('试提时瓶身相对夹爪滑动')
            if raised[2] >= 19 and target[2] - bottle[2] >= 16:
                self.phase = 'done'
                return None
            if raised[2] >= 20 or np.linalg.norm(raised[:2]) > 3:
                raise ValueError('试提位移异常')
            return self.move(2, 20 - raised[2], error)

        if gap_mm < diameter_mm + 5:
            raise ValueError('夹爪开度不足')
        if self.last_target is not None and np.linalg.norm(target - self.last_target) > 12:
            raise ValueError('瓶身位置跳变')
        self.last_target = target
        if self.last_move is not None:
            axis, previous = self.last_move
            self.stalled = self.stalled + 1 if previous - abs(error[axis]) < .5 else 0
            if self.stalled >= 3:
                raise ValueError('连续三步视觉误差未缩小')
        if np.any(abs(error) > [90, 40, 40]):
            raise ValueError('目标超出近距离对位范围')
        for axis in ((self.axis,) if self.axis is not None else (1, 2, 0)):
            if abs(error[axis]) > 2:
                self.phase = 'approach' if axis == 0 else 'align'
                return self.move(axis, .8 * error[axis], error)
        self.phase = 'aligned' if self.axis is not None else 'close'
        return None
