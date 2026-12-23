"""Observe onboard navigation. Publish only RViz markers."""
from collections import deque
from copy import deepcopy
from math import hypot
from time import monotonic

import rclpy
from aimdk_msgs.msg import TaskMasterState, PncTaskRequest, PncTaskResponse
from nav_msgs.msg import Odometry
from rclpy.node import Node
from rclpy.qos import QoSProfile, ReliabilityPolicy
from visualization_msgs.msg import Marker, MarkerArray

from .status import status


class Monitor(Node):
    def __init__(self):
        super().__init__('x2_task_monitor')
        self.output = self.create_publisher(MarkerArray, '/x2_ota_nav/monitor', 1)
        self.state = self.pose = self.goal = None
        self.state_at = self.pose_at = self.goal_at = 0
        self.trace = deque(maxlen=2000)
        self.last = ''
        qos = QoSProfile(depth=10, reliability=ReliabilityPolicy.BEST_EFFORT)
        for cls, topic, callback in (
            (TaskMasterState, '/task_master/state', self.on_state),
            (Odometry, '/slam/lidar_odom', self.on_pose),
            (PncTaskRequest, '/aima/te/pnc_task_request', self.on_request),
            (PncTaskResponse, '/aima/pnc/pnc_task_response', self.on_feedback),
        ):
            self.create_subscription(cls, topic, callback, qos)
        self.create_timer(0.2, self.draw)

    def clear(self):
        self.trace.clear()
        self.pose = self.goal = None

    def on_state(self, s):
        if (not self.state or s.loc_map_id != self.state.loc_map_id
                or s.slam_state != 3 or monotonic() - self.state_at > 2.5):
            self.clear()
        self.state, self.state_at = s, monotonic()

    def on_pose(self, msg):
        if msg.header.frame_id != 'map' or msg.child_frame_id != 'torso_link':
            return
        self.pose, self.pose_at = msg.pose.pose, monotonic()

    def on_request(self, req):
        if req.task_request != 1:
            return
        self.goal = None
        if (self.state and req.map_id == self.state.loc_map_id and req.task_type == 2
                and req.target_pose.header.frame_id == 'map'):
            self.goal, self.goal_at = req, monotonic()

    def on_feedback(self, msg):
        g = self.goal
        if g and (g.map_id, g.task_id, g.task_type) == (msg.map_id, msg.task_id, msg.task_type):
            if msg.task_status in (2, 4, 22, 31):
                self.goal = None
            else:
                self.goal_at = monotonic()

    def draw(self):
        now = monotonic()
        s = self.state if now - self.state_at <= 2.5 else None
        label = status(s) if s else 'NO FRESH TASK STATE'
        valid = s and s.slam_state == 3 and self.pose and now - self.pose_at <= 1
        if not valid:
            self.clear()
            label += '\nNO LIVE POSE'
        if label != self.last:
            self.get_logger().info(label.replace('\n', ' | '))
            self.last = label
        markers = MarkerArray()

        def add(i, kind, color, scale):
            m = Marker(id=i, type=kind, ns='monitor')
            m.header.frame_id = 'map'
            m.lifetime.sec = 1
            m.pose.orientation.w = 1.0
            m.color.r, m.color.g, m.color.b, m.color.a = (*color, 1.0)
            m.scale.x, m.scale.y, m.scale.z = scale
            markers.markers.append(m)
            return m

        text = add(0, Marker.TEXT_VIEW_FACING, (1., .85, .1), (0., 0., .32))
        if valid:
            robot = add(1, Marker.ARROW, (.1, .85, .25), (.85, .22, .22))
            robot.pose = deepcopy(self.pose)
            p = robot.pose.position
            p.z = .15
            text.pose.position.x, text.pose.position.y = p.x, p.y + 1.7
            if self.trace:
                q = self.trace[-1]
                distance = hypot(p.x - q.x, p.y - q.y)
                if distance > 1.5:
                    self.trace.clear()
            if not self.trace or distance >= .05:
                self.trace.append(p)
            if len(self.trace) > 1:
                add(2, Marker.LINE_STRIP, (.1, .4, 1.), (.07, 0., 0.)).points = list(self.trace)
            if self.goal and now - self.goal_at <= 10:
                goal = add(3, Marker.ARROW, (1., .15, .1), (.85, .22, .22))
                goal.pose = deepcopy(self.goal.target_pose.pose)
                goal.pose.position.z = .18
                label += f'\nPNC goal {self.goal.task_id}'
        text.pose.position.z = .4
        text.text = label
        self.output.publish(markers)


def main():
    rclpy.init()
    node = Monitor()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.try_shutdown()
