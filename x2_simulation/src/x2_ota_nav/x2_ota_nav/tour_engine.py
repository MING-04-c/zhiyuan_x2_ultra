"""TaskMaster client. All ROS work runs on the Live executor."""
import secrets
import time

from .mission_store import inside
from .tour_protocol import Response, request, catalog
from google.protobuf.message import DecodeError


def matches(active, key, task):
    return bool(active and active['map'] == key and active['id'] == task)


def guard(command, key, task, state, info):
    if command == 'start':
        if not state['idle']:
            return '等待机载任务引擎空闲'
    else:
        active = state['active_tour']
        if not matches(active, key, task):
            return '当前运行任务与所选导览不符'
        if command == 'stop':
            return ''
        if active['paused'] != (command == 'resume'):
            return '任务状态已改变'
        if command == 'pause':
            return ''
    if state['map'] != key:
        return '请先在机器人端定位到所选地图'
    if not info or not state['pose'] or not inside(info, *state['pose'][:2]):
        return '等待有效定位'
    return ''


class TourEngine:
    def __init__(self, node, live, qos):
        from std_msgs.msg import UInt8MultiArray
        from aimdk_msgs.srv import GetMcAction
        self.node, self.live = node, live
        self.pub = node.create_publisher(UInt8MultiArray, '/task_master/request', qos)
        self.sub = node.create_subscription(UInt8MultiArray, '/task_master/response', self.receive, qos)
        self.mc = node.create_client(GetMcAction, '/aimdk_5Fmsgs/srv/GetMcAction')
        self.pending = {}
        self.checking = None
        self.ready_after = time.monotonic() + 1
        node.create_timer(.1, self.tick)

    def notify(self, job, result=None, error=''):
        self.live.tour_results.put((job, result, error))

    def receive(self, msg):
        try:
            response = Response.FromString(bytes(msg.data))
        except DecodeError:
            return
        if response.id not in self.pending or response.code == 2:
            return
        job, _ = self.pending.pop(response.id)
        command, key, task, _, _ = job
        if response.code:
            self.notify(job, error=response.error_message or '机载任务引擎拒绝了请求')
            return
        if command in ('list', 'detail'):
            try:
                items = catalog(response, key)
                if command == 'detail' and task not in items:
                    raise ValueError('导览不存在或地图已改变，请刷新')
                self.notify(job, items)
            except ValueError as exc:
                self.notify(job, error=str(exc))
        else:
            self.notify(job, True)

    def send(self, job):
        from std_msgs.msg import UInt8MultiArray
        command, key, task, info, created = job
        if command not in ('list', 'detail'):
            reason = guard(command, key, task, self.live.snapshot(), info)
            if reason or time.monotonic() - created > 3:
                self.notify(job, error=reason or '操作已过期，请检查现场状态')
                return
        if not self.pub.get_subscription_count() or not self.node.count_publishers(self.sub.topic_name):
            self.notify(job, error='任务引擎通信未就绪，请刷新')
            return
        number = secrets.randbelow(2_000_000_000) + 1_000_000
        while number in self.pending:
            number += 1
        payload = request(number, command, key, task)
        self.pub.publish(UInt8MultiArray(data=list(payload)))
        self.pending[number] = (job, time.monotonic() + 6)

    def tick(self):
        now = time.monotonic()
        if now < self.ready_after:
            return
        for number, (job, deadline) in list(self.pending.items()):
            if now > deadline:
                del self.pending[number]
                self.notify(job, error='未收到匹配回复，请核对机载状态')
        if not self.live.tour_jobs.empty():
            job = self.live.tour_jobs.get()
            try:
                self.dispatch(job)
            except Exception as exc:
                self.notify(job, error=str(exc))
        if self.checking:
            job, future = self.checking
            if not future.done() and now - job[-1] < 2:
                return
            self.checking = None
            try:
                if not future.done():
                    future.cancel()
                    raise RuntimeError('运控状态查询超时')
                info = future.result().info
                if info.action_desc not in ('STAND_DEFAULT', 'LOCOMOTION_DEFAULT') or info.status.value != 100:
                    raise RuntimeError('运控未就绪 · ' + info.action_desc)
                self.send(job)
            except Exception as exc:
                self.notify(job, error=str(exc))

    def dispatch(self, job):
        from aimdk_msgs.srv import GetMcAction
        command = job[0]
        if command in ('list', 'detail'):
            self.send(job)
            return
        if not self.live.allow_tours:
            raise RuntimeError('只读模式')
        if command == 'stop' and self.checking:
            self.checking[1].cancel()
            self.checking = None
        if command in ('start', 'resume'):
            if self.checking or not self.mc.service_is_ready():
                raise RuntimeError('运控状态服务不可用')
            req = GetMcAction.Request()
            req.request.header.stamp = self.node.get_clock().now().to_msg()
            self.checking = (job, self.mc.call_async(req))
        else:
            self.send(job)
