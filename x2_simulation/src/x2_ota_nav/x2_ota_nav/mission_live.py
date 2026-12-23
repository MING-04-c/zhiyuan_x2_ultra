"""Read the current onboard map, localization and tour state."""
from collections import deque
import math
import threading
from queue import SimpleQueue
import time

from .mission_store import grid_png
from .status import status


def yaw(q):
    return math.atan2(2*(q.w*q.z+q.x*q.y), 1-2*(q.y*q.y+q.z*q.z))


def tour_status(state):
    tour = state.fix_line_intro_state
    # Only set_task_* is valid independently of the task engine's main state.
    preset = None
    active = None
    if tour.set_task_id:
        preset = dict(id=str(tour.set_task_id), name=tour.set_task_name)
    if state.main_state == 3 and tour.task_id:
        active = dict(id=str(tour.task_id), name=tour.task_name, map=str(tour.map_id),
                      paused=state.sub_state == 2, remaining=tour.rest_site_number,
                      target=str(tour.cur_target_id) if tour.fix_line_intro_state in (0, 1) else None)
    return preset, active


class Live:
    def __init__(self, library, allow_tours=False):
        self.allow_tours = allow_tours
        self.tour_jobs = SimpleQueue()
        self.tour_results = SimpleQueue()
        self.tour_error = ''
        self.library = library
        self.lock = threading.Lock()
        self.key = ''
        self.idle = False
        self.label = '离线'
        self.idle_record = None
        self.preset = self.active_tour = None
        self.stamp = self.pose_stamp = 0
        self.pose = None
        self.trail = deque(maxlen=1000)
        self.closed = threading.Event()

    def snapshot(self):
        with self.lock:
            fresh = time.monotonic()-self.stamp < 3
            pose_ok = fresh and time.monotonic()-self.pose_stamp < 1.5
            return dict(idle=fresh and self.idle, map=self.key if fresh else '', status=self.label if fresh else '未收到实时任务状态',
                        preset=self.preset if fresh else None,
                        active_tour=self.active_tour if fresh else None,
                        idle_record=self.idle_record if fresh else None,
                        pose=self.pose if pose_ok else None, trail=list(self.trail) if pose_ok else [])

    def serve(self):
        import rclpy
        from rclpy.node import Node
        from rclpy.executors import SingleThreadedExecutor
        from rclpy.qos import QoSProfile, ReliabilityPolicy, DurabilityPolicy
        from aimdk_msgs.msg import TaskMasterState
        from nav_msgs.msg import Odometry, OccupancyGrid
        node = Node('x2_mission_library')
        qos = QoSProfile(depth=1,reliability=ReliabilityPolicy.BEST_EFFORT)
        try:
            from .tour_engine import TourEngine
            TourEngine(node, self, QoSProfile(depth=20, reliability=ReliabilityPolicy.BEST_EFFORT))
        except ImportError as exc:
            self.tour_error = str(exc)
        from aimdk_msgs.srv import GetStoredMapByName
        stored = node.create_client(GetStoredMapByName, '/aimdk_5Fmsgs/srv/GetStoredMapByName')
        current = {'sub': None, 'future': None, 'next': 0}

        def lookup(key, name):
            now = time.monotonic()
            if not name or now < current['next'] or not stored.service_is_ready():
                return
            if current['future'] is not None:
                current['future'].cancel()
            request = GetStoredMapByName.Request(map_name=name)
            request.header.stamp = node.get_clock().now().to_msg()
            current['next'] = now + 60
            current['future'] = stored.call_async(request)

            def receive(future):
                if future.cancelled() or future is not current['future'] or self.key != key:
                    return
                current['future'] = None
                if future.exception():
                    node.get_logger().warning(str(future.exception()))
                    return
                result = future.result()
                if result.code or str(result.map_id) != key:
                    node.get_logger().warning('保存地图查询失败或返回 ID 不匹配')
                    return
                current['next'] = math.inf
                i = result.map_info
                if not i.width or not i.height or len(result.data) != i.width*i.height or i.resolution <= 0:
                    node.get_logger().info('仅返回地图信息，机载图片路径 ' + result.map_path)
                    return
                # The stored map reports its upper-left corner. Its cell array
                # uses the same bottom-up row order as the live OccupancyGrid.
                angle = yaw(i.origin.orientation)
                height_m = i.height * i.resolution
                info = dict(width=i.width, height=i.height, resolution=i.resolution,
                            x=i.origin.position.x + height_m * math.sin(angle),
                            y=i.origin.position.y - height_m * math.cos(angle), yaw=angle,
                            source='stored', version=str(result.map_version))
                self.library.grid(key, info, grid_png(i.width, i.height, result.data))
            current['future'].add_done_callback(receive)


        def state(s):
            key = str(s.loc_map_id) if s.slam_state == 3 and s.loc_map_id else ''
            with self.lock:
                changed = self.key != key or time.monotonic()-self.stamp > 3
                self.key,self.label,self.stamp = key,status(s),time.monotonic()
                self.idle = s.main_state == 0
                self.preset, self.active_tour = tour_status(s)
                t = s.fix_line_intro_state
                self.idle_record = (dict(map=key,name=t.task_name,id=str(t.task_id))
                                    if s.main_state == 0 and t.task_id and str(t.map_id)==key else None)
                if changed:
                    self.pose = None
                    self.trail.clear()
            if changed:
                current['next'] = 0
                if current['future'] is not None:
                    current['future'].cancel()
                    current['future'] = None
                if current['sub']:
                    node.destroy_subscription(current['sub'])
                    current['sub'] = None
                if key:
                    self.library.map(key,s.loc_map_name or key)
                    def grid(msg):
                        if self.key != key or msg.header.frame_id != 'map' or time.monotonic()-self.stamp > 3:
                            return
                        i = msg.info
                        info = dict(source='topic',width=i.width,height=i.height,resolution=i.resolution,
                                    x=i.origin.position.x,y=i.origin.position.y,yaw=yaw(i.origin.orientation))
                        if i.resolution > 0 and i.width and i.height:
                            self.library.grid(key,info,grid_png(i.width,i.height,msg.data))
                    current['sub'] = node.create_subscription(OccupancyGrid,'/map',grid,
                        QoSProfile(depth=1,reliability=ReliabilityPolicy.RELIABLE,
                                   durability=DurabilityPolicy.TRANSIENT_LOCAL))
            if key:
                lookup(key, s.loc_map_name)
            if key and s.main_state == 3:
                t = s.fix_line_intro_state
                if t.task_id and str(t.map_id) == key:
                    self.library.observe(key,str(t.task_id),t.task_name)
        def odom(msg):
            if msg.header.frame_id != 'map' or msg.child_frame_id != 'torso_link':
                return
            p = msg.pose.pose
            with self.lock:
                if not self.key or time.monotonic()-self.stamp > 3:
                    return
                pos = [p.position.x,p.position.y,math.degrees(yaw(p.orientation))]
                if self.trail and (time.monotonic()-self.pose_stamp > 1.5 or math.dist(self.trail[-1],pos[:2]) > 1.5):
                    self.trail.clear()
                self.pose,self.pose_stamp = pos,time.monotonic()
                if not self.trail or math.dist(self.trail[-1],pos[:2]) > .05:
                    self.trail.append(pos[:2])
        node.create_subscription(TaskMasterState,'/task_master/state',state,qos)
        node.create_subscription(Odometry,'/slam/lidar_odom',odom,qos)
        # Navigation runs in a separate Qt thread with its own ROS callbacks.
        executor = SingleThreadedExecutor()
        executor.add_node(node)
        try:
            while not self.closed.is_set() and rclpy.ok():
                executor.spin_once(timeout_sec=.25)
        finally:
            executor.shutdown()
            node.destroy_node()
