"""Route execution for the desktop editor."""
import math
import threading
import time
from queue import SimpleQueue, Empty
from PyQt5 import QtCore as C

from .mission_store import inside


class Runner(C.QThread):
    progress = C.pyqtSignal(int, str)
    result = C.pyqtSignal(str)

    def __init__(self, task, info, live):
        super().__init__()
        self.task, self.info, self.live = task, info, live
        self.cancel = threading.Event()
        self.advance = threading.Event()
        self.commands = SimpleQueue()

    def check(self, point=None):
        if self.cancel.is_set():
            raise RuntimeError('已取消后续点位')
        state = self.live.snapshot()
        pose = state['pose']
        if state['map'] != self.task['map_id'] or not pose or not inside(self.info, *pose[:2]):
            raise RuntimeError('地图或定位异常，已中止后续步骤')
        if point and math.hypot(pose[0]-point['x'], pose[1]-point['y']) > .35:
            raise RuntimeError('到点距离超过 0.35 m，取消到点动作')

    def run(self):
        try:
            self.execute()
            self.result.emit('已取消后续点位' if self.cancel.is_set() else '本地路线完成')
        except Exception as exc:
            self.result.emit(f'中止 · {exc}')

    def execute(self):
        from .client import Navigator, pose_request, PncTaskRequest
        from aimdk_msgs.srv import PlayTts
        from aimdk_msgs.msg import TtsPriorityLevel
        import uuid

        runner = self

        class RouteNavigator(Navigator):
            def ready(self, map_id=None, resume=False):
                super().ready(map_id, resume)
                runner.check()

            navigation_paused = False
            pending_control = None
            phase = ''

            def send(self, request, command):
                if command in ('pause', 'resume', 'stop'):
                    # The official pause example uses map 0. Keep the original
                    # request intact for feedback matching and resume.
                    request = PncTaskRequest(task_id=request.task_id,
                                             map_id=0 if command == 'pause' else request.map_id,
                                             max_forward_speed=.2)
                    request.target_pose.pose.orientation.w = 1.
                super().send(request, command)

            def matches(self, request, msg):
                return super().matches(request, msg) or (
                    self.pending_control and self.pending_control[0] == 'pause'
                    and msg.task_id == request.task_id and msg.map_id == 0
                    and msg.task_type == request.task_type and msg.task_status == 3)

            def stop_result(self, request):
                def terminal():
                    return any(self.matches(request, m) and m.task_status in (2, 4, 22, 31)
                               for m in self.responses)
                return 'STOPPED' if self.wait(terminal, 3) else 'UNKNOWN'

            def on_progress(self, request, status):
                try:
                    runner.check()
                    self.update_control(request, status)
                except (RuntimeError, ValueError) as exc:
                    self.reason = str(exc)
                    raise KeyboardInterrupt from None

            def update_control(self, request, status):
                if status in (2, 4, 22, 31):
                    self.phase = '到达目标' if status == 4 else '导航失败'
                    runner.progress.emit(index, self.phase)
                    return
                if self.pending_control:
                    command, deadline = self.pending_control
                    if status == (3 if command == 'pause' else 1):
                        self.pending_control = None
                    elif time.monotonic() > deadline:
                        raise RuntimeError('控制指令未确认，已请求停止')
                    else:
                        return
                if status is not None:
                    self.navigation_paused = status == 3
                    phase = {1: '导航中', 3: '导航已暂停'}.get(status, f'导航反馈 {status}')
                    if phase != self.phase:
                        self.phase = phase
                        runner.progress.emit(index, phase)
                    return
                try:
                    target, command = runner.commands.get_nowait()
                except Empty:
                    return
                if target != index:
                    return
                if command == 'resume' and self.navigation_paused:
                    self.ready(request.map_id, resume=True)
                    if any(m.task_id == request.task_id and m.task_status != 3
                           for m in self.responses):
                        raise RuntimeError('暂停状态已变化，取消恢复')
                elif command != 'pause' or self.phase != '导航中':
                    return
                runner.check()
                self.send(request, command)
                self.pending_control = command, time.monotonic() + 8
                runner.progress.emit(index, '等待暂停反馈' if command == 'pause' else '等待恢复反馈')

        self.check()
        node = RouteNavigator()
        try:
            points = self.task['points']
            config = dict(map_id=int(self.task['map_id']), speed_mps=.2, radius_m=.25,
                          stations=dict(enumerate(points)))
            requests = [pose_request(config, i) for i in range(len(points))]
            if any(not inside(self.info, p['x'], p['y']) for p in points):
                raise ValueError('存在超出地图范围的目标点')
            if any(p.get('speech') for p in points):
                voice = node.create_client(PlayTts, '/aimdk_5Fmsgs/srv/PlayTts')
                if not voice.wait_for_service(timeout_sec=3):
                    raise RuntimeError('语音服务不可用')
            for index, (point, request) in enumerate(zip(points, requests)):
                self.check()
                self.progress.emit(index, '检查运控并导航')
                node.navigation_paused = False
                node.pending_control = None
                node.phase = ''
                node.reason = ''
                result = node.navigate(request)
                if result == 'FINISHED' and (node.pending_control or not self.commands.empty()):
                    raise RuntimeError('到点时控制请求未确认，已取消后续步骤')
                if result != 'FINISHED':
                    raise RuntimeError(f'{node.reason or "导航中止"}（{result}），请现场核对机器人是否已停止')
                self.check(point)
                if point.get('speech'):
                    req = PlayTts.Request()
                    req.header.header.stamp = node.get_clock().now().to_msg()
                    req.tts_req.text = point['speech']
                    req.tts_req.trace_id = uuid.uuid4().hex
                    req.tts_req.domain = 'x2_missions'
                    req.tts_req.priority_level.value = TtsPriorityLevel.INTERACTION_L6
                    req.tts_req.is_interrupted = False
                    self.check(point)
                    future = voice.call_async(req)
                    if not node.wait(future.done, 5) or not future.result().tts_resp.is_success:
                        raise RuntimeError('讲解请求未确认，已取消后续导航')
                    self.advance.clear()
                    self.progress.emit(index, '等待讲解结束确认 · '+point['speech'])
                    while not self.advance.wait(.2):
                        self.check(point)
                if point.get('wait_s'):
                    self.progress.emit(index, f"停留 {point['wait_s']} 秒")
                    end = time.monotonic() + point['wait_s']
                    while time.monotonic() < end:
                        self.check(point)
                        if self.cancel.wait(.2):
                            return
        finally:
            node.destroy_node()
