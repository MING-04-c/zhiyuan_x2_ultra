"""Synchronous client for X2 onboard point-to-point navigation."""
import argparse
from collections import deque
import fcntl
import math
from pathlib import Path
import time

import rclpy
from rclpy.signals import SignalHandlerOptions
import yaml
from ament_index_python.packages import get_package_share_directory
from aimdk_msgs.msg import PncTaskRequest, PncTaskResponse, TaskMasterState
from aimdk_msgs.srv import GetMcAction
from nav_msgs.msg import Odometry
from geometry_msgs.msg import PointStamped
from rclpy.node import Node
from rclpy.qos import QoSProfile, ReliabilityPolicy, DurabilityPolicy

COMMANDS = {'go': 1, 'stop': 2, 'pause': 3, 'resume': 4, 'query': 5}
PLANNING_NAVI_TO_POSE_2D = 2


def station_request(config, station):
    data = yaml.safe_load(Path(config).read_text())
    if not isinstance(data, dict) or type(data.get('map_id')) is not int:
        raise ValueError('请配置机载 map_id')
    if not 0 < data['map_id'] < 2**64:
        raise ValueError('无效 map_id')
    return pose_request(data, station)

def pose_request(data, station):
    point = data['stations'][station]
    values = [point['x'], point['y'], point['yaw_deg'], data['speed_mps'], data['radius_m']]
    if any(type(v) not in (int, float) or not math.isfinite(v) for v in values):
        raise ValueError('请填写有限数值的工位坐标、朝向、速度和半径')
    x, y, yaw, speed, radius = map(float, values)
    if not 0 < speed <= 0.8 or radius < 0.25:
        raise ValueError('速度应在 (0, 0.8] m/s，半径至少 0.25 m')
    request = PncTaskRequest(map_id=data['map_id'], max_forward_speed=speed,
                             target_pose_radius=radius, pnc_mode=0,
                             task_type=PLANNING_NAVI_TO_POSE_2D,
                             task_request=COMMANDS['go'])
    request.target_pose.header.frame_id = 'map'
    pose = request.target_pose.pose
    pose.position.x, pose.position.y = x, y
    pose.orientation.z = math.sin(math.radians(yaw) / 2)
    pose.orientation.w = math.cos(math.radians(yaw) / 2)
    return request


def yaw_degrees(pose):
    x, y, z, w = (pose.orientation.x, pose.orientation.y,
                  pose.orientation.z, pose.orientation.w)
    yaw = math.atan2(2 * (w * z + x * y), 1 - 2 * (y * y + z * z))
    return math.degrees(yaw)


def format_pose(pose):
    return (f'x={pose.position.x:.3f} m y={pose.position.y:.3f} m '
            f'yaw_deg={yaw_degrees(pose):.1f}')


class Navigator(Node):
    def __init__(self):
        super().__init__('x2_ota_nav')
        self.state = None
        self.odom = None
        self.state_time = self.odom_time = 0
        self.responses = deque(maxlen=32)
        best = ReliabilityPolicy.BEST_EFFORT
        retained = DurabilityPolicy.TRANSIENT_LOCAL
        events = QoSProfile(depth=10, reliability=best, durability=retained)
        self.pub = self.create_publisher(PncTaskRequest, '/aima/te/pnc_task_request',
                                         QoSProfile(depth=10, reliability=best))
        self.create_subscription(TaskMasterState, '/task_master/state', self.on_state, events)
        self.create_subscription(Odometry, '/slam/lidar_odom', self.on_odom,
                                 QoSProfile(depth=1, durability=retained))
        self.feedback = self.create_subscription(PncTaskResponse, '/aima/pnc/pnc_task_response',
                                                 self.responses.append, events)
        self.mode = self.create_client(GetMcAction, '/aimdk_5Fmsgs/srv/GetMcAction')

    def on_state(self, state):
        # Require a periodic update after the retained sample.
        if self.state is not None:
            self.state_time = time.monotonic()
        self.state = state

    def on_odom(self, odom):
        if self.odom is not None and odom.header.stamp != self.odom.header.stamp:
            self.odom_time = time.monotonic()
        self.odom = odom

    def wait(self, condition, seconds):
        deadline = time.monotonic() + seconds
        while not condition():
            if time.monotonic() >= deadline or not rclpy.ok():
                return False
            rclpy.spin_once(self, timeout_sec=0.1)
        return True

    def ready(self, map_id=None, resume=False):
        self.wait(lambda: self.state_time and self.odom_time and self.pub.get_subscription_count()
                  and self.count_publishers(self.feedback.topic_name) and self.mode.service_is_ready(), 5)
        if not self.mode.service_is_ready():
            raise RuntimeError('GetMcAction 不可用')
        for _ in range(3):
            request = GetMcAction.Request()
            request.request.header.stamp = self.get_clock().now().to_msg()
            future = self.mode.call_async(request)
            if self.wait(future.done, 0.5):
                break
            future.cancel()
        else:
            raise RuntimeError('运控状态查询超时')
        info = future.result().info
        state = self.state
        if state is None or time.monotonic() - self.state_time > 2.5:
            raise RuntimeError('任务引擎状态未持续更新')
        print(f'map_id={state.loc_map_id} slam={state.slam_state} main={state.main_state} '
              f'mode={info.action_desc} status={info.status.value}', flush=True)
        if state.slam_state == TaskMasterState.SLAM_STATE_LOCALIZATION:
            print(f'map_name={state.loc_map_name}' if state.loc_map_name else '机载状态未返回地图名称')
        if not self.pub.get_subscription_count() or not self.count_publishers(self.feedback.topic_name):
            raise RuntimeError('PNC 请求或反馈端点未连接')
        if state.slam_state != 3 or not state.loc_map_id or map_id not in (None, state.loc_map_id):
            raise RuntimeError('请在机载端完成对应地图的重定位')
        if (self.odom is None or time.monotonic() - self.odom_time > 1
                or self.odom.header.frame_id != 'map'
                or self.odom.child_frame_id != 'torso_link'):
            raise RuntimeError('缺少持续更新的 map → torso_link 定位')
        print('当前位置（map） ' + format_pose(self.odom.pose.pose), flush=True)
        if info.action_desc not in ('STAND_DEFAULT', 'LOCOMOTION_DEFAULT') or info.status.value != 100:
            raise RuntimeError('运控模式未就绪')
        if not resume and state.main_state != 0:
            raise RuntimeError('任务引擎忙')

    def send(self, request, command):
        now = self.get_clock().now().to_msg()
        request.header.stamp = request.header.meas_stamp = now
        request.header.frame_id = 'map'
        request.target_pose.header.stamp = now
        request.task_type = PLANNING_NAVI_TO_POSE_2D
        request.task_request = COMMANDS[command]
        self.pub.publish(request)
        print(f'{command} map_id={request.map_id} task_id={request.task_id}', flush=True)

    def goto_station(self, station, config, timeout=120):
        request = station_request(config, station)
        return self.navigate(request, timeout)

    def pick(self, yaw):
        self.ready()
        map_id = self.state.loc_map_id
        points = deque(maxlen=1)
        sub = self.create_subscription(PointStamped, '/x2_ota_nav/selected_point',
                                       points.append, 1)
        try:
            print('请在 RViz 选择 Publish Point，点击目标位置（Ctrl+C 取消）', flush=True)
            if not self.wait(lambda: bool(points), 300):
                raise RuntimeError('等待取点超时，请重新运行 nav pick')
        finally:
            self.destroy_subscription(sub)
        msg = points[0]
        if msg.header.frame_id != 'map':
            raise ValueError('请将 RViz Fixed Frame 设为 map 后重新取点')
        self.ready(map_id)
        if yaw is None:
            yaw = yaw_degrees(self.odom.pose.pose)
        point = dict(x=msg.point.x, y=msg.point.y, yaw_deg=yaw)
        request = pose_request(dict(map_id=map_id, stations={'pick': point},
                                    speed_mps=0.2, radius_m=0.25), 'pick')
        print(f'目标 map_id={map_id} {format_pose(request.target_pose.pose)}')
        print('限速 0.2 m/s，目标半径 0.25 m')
        if input('输入 GO 并回车启动真机导航，其他输入取消 > ').strip() != 'GO':
            return 'CANCELLED'
        return self.navigate(request)

    def navigate(self, request, timeout=120):
        lock = Path.home() / '.ros' / 'x2_ota_nav.lock'
        lock.parent.mkdir(exist_ok=True)
        with lock.open('a') as handle:
            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
            pending = lock.with_suffix('.pending')
            if pending.exists():
                raise RuntimeError(f'上次任务结果未知，核对后再清理 {pending}: {pending.read_text()}')
            self.ready(request.map_id)
            request.task_id = time.time_ns() // 1_000_000
            pending.write_text(f'{request.map_id} {request.task_id}\n')
            try:
                self.send(request, 'go')
                result = self.track(request, timeout)
            except KeyboardInterrupt:
                self.send(request, 'stop')
                result = self.stop_result(request)
            if result in ('FINISHED', 'FAILED', 'STOPPED'):
                pending.unlink()
            return result

    def stop_result(self, request):
        return 'UNKNOWN'

    def on_progress(self, request, status):
        if status is not None:
            print(f"task_status={status}", flush=True)

    def matches(self, request, msg):
        return (msg.task_id == request.task_id and msg.map_id == request.map_id
                and msg.task_type == PLANNING_NAVI_TO_POSE_2D)

    def track(self, request, timeout):
        deadline = time.monotonic() + timeout
        inquiry = time.monotonic() + 3
        previous = time.monotonic()
        while time.monotonic() < deadline:
            now = time.monotonic()
            if getattr(self, 'navigation_paused', False):
                deadline += now - previous
            previous = now
            self.on_progress(request, None)
            rclpy.spin_once(self, timeout_sec=0.1)
            while self.responses:
                msg = self.responses.popleft()
                if not self.matches(request, msg):
                    continue
                self.on_progress(request, msg.task_status)
                if msg.task_status == 4:
                    return 'FINISHED'
                if msg.task_status in (2, 22, 31):
                    return 'FAILED'
            now = time.monotonic()
            if (now - self.state_time > 2.5 or now - self.odom_time > 1
                    or self.state.slam_state != 3 or self.state.loc_map_id != request.map_id):
                break
            if now >= inquiry:
                self.send(request, 'query')
                inquiry = now + 5
        self.send(request, 'stop')
        return 'UNKNOWN'

    def control(self, command, map_id, task_id):
        if command == 'resume':
            self.ready(map_id, resume=True)
        if not self.wait(lambda: self.pub.get_subscription_count(), 4):
            raise RuntimeError('PNC 未连接')
        self.send(PncTaskRequest(map_id=map_id, task_id=task_id), command)
        self.responses.clear()

        def matched():
            return any(m.task_id == task_id and m.map_id == map_id
                       and m.task_type == PLANNING_NAVI_TO_POSE_2D
                       for m in self.responses)

        if not self.wait(matched, 3):
            raise RuntimeError('未收到匹配反馈，请核对机器人状态')
        msg = next(m for m in reversed(self.responses)
                   if m.task_id == task_id and m.map_id == map_id
                   and m.task_type == PLANNING_NAVI_TO_POSE_2D)
        print(f'收到 task_status={msg.task_status}，需核对指令是否生效')


def main():
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers(dest='command', required=True)
    pick = commands.add_parser('pick', help='从 RViz 取点，确认后导航')
    pick.add_argument('--yaw-deg', type=float, help='到点朝向（度），默认使用取点时的朝向')
    commands.add_parser('check')
    default_config = Path(get_package_share_directory('x2_ota_nav')) / 'config/stations.yaml'
    for name, help_text in (('preview', '离线校验工位请求'), ('go', '发送真机导航任务')):
        station_command = commands.add_parser(name, help=help_text)
        station_command.add_argument('station')
        station_command.add_argument('--config', default=default_config)
    for command in ('pause', 'resume', 'stop', 'query'):
        control = commands.add_parser(command)
        control.add_argument('map_id', type=int)
        control.add_argument('task_id', type=int)
    args = parser.parse_args()
    if args.command == 'preview':
        try:
            request = station_request(args.config, args.station)
        except (ValueError, KeyError, TypeError, OSError, yaml.YAMLError) as error:
            print(f'导航配置异常 {error}')
            return 1
        print(f'PREVIEW station={args.station} map_id={request.map_id} '
              f'task_type={request.task_type} task_request={request.task_request} '
              f'pnc_mode={request.pnc_mode}')
        print('目标（map） ' + format_pose(request.target_pose.pose))
        print(f'限速 {request.max_forward_speed:g} m/s，目标半径 {request.target_pose_radius:g} m')
        return 0
    rclpy.init(args=[], signal_handler_options=SignalHandlerOptions.NO)
    node = Navigator()
    try:
        if args.command == 'check':
            node.ready()
            print('READY')
        elif args.command in ('go', 'pick'):
            if args.command == 'pick':
                result = node.pick(args.yaw_deg)
            else:
                result = node.goto_station(args.station, args.config)
            print(result)
            return int(result not in ('FINISHED', 'CANCELLED'))
        else:
            node.control(args.command, args.map_id, args.task_id)
    except (EOFError, KeyboardInterrupt):
        print('已中断，请核对真机状态')
        return 130
    except (RuntimeError, ValueError, KeyError, TypeError, OSError, yaml.YAMLError) as error:
        print(f'导航异常: {error}')
        return 1
    finally:
        node.destroy_node()
        if rclpy.ok():
            rclpy.shutdown()
