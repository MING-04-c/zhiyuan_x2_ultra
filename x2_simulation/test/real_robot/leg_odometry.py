"""Convert X2 chest IMU poses to base poses using time-aligned robot TF."""
from collections import deque
import numpy as np
from scipy.spatial.transform import Rotation
from geometry_msgs.msg import TransformStamped
from nav_msgs.msg import Odometry
from rclpy.qos import qos_profile_sensor_data
from rclpy.time import Time
from tf2_ros import TransformBroadcaster, TransformException

SOURCE = "/aima/mc/leg_odometry"
IMU = "lidar_imu_chest_front"


def xyz(v):
    return np.array([v.x, v.y, v.z])


def rotation(q):
    return Rotation.from_quat([q.x, q.y, q.z, q.w])


def base_pose(pose, mount):
    # T_leg_base = T_leg_imu * inverse(T_base_imu)
    r = rotation(pose.orientation) * rotation(mount.rotation).inv()
    return xyz(pose.position) - r.apply(xyz(mount.translation)), r


class LegOdometry:
    def __init__(self, node, buffer, emit=None):
        self.node, self.tf = node, buffer
        self.pending = deque(maxlen=100)
        self.history = deque(maxlen=20)
        self.last = 0
        self.emit = emit
        if emit is None:
            self.publisher = node.create_publisher(Odometry, "/odom", 10)
            self.broadcaster = TransformBroadcaster(node)
        node.create_subscription(Odometry, SOURCE, self.receive, qos_profile_sensor_data)
        node.create_timer(0.02, self.update)

    def receive(self, msg):
        if (msg.header.frame_id, msg.child_frame_id) != ("leg_odom", IMU):
            self.node.get_logger().warning("腿部里程计坐标系不符合预期", throttle_duration_sec=5)
            return
        stamp = Time.from_msg(msg.header.stamp)
        if stamp.nanoseconds > self.last:
            self.pending.append((stamp, msg))

    def update(self):
        now = self.node.get_clock().now().nanoseconds
        # Dynamic torso TF can arrive after odometry. Use the newest bracketed sample.
        for stamp, msg in reversed(self.pending):
            ns = stamp.nanoseconds
            if ns <= self.last or abs(ns - now) >= 3_000_000_000:
                continue
            try:
                mount = self.tf.lookup_transform("base_link", IMU, stamp).transform
            except TransformException:
                continue
            try:
                p, r = base_pose(msg.pose.pose, mount)
            except ValueError:
                continue
            if not np.isfinite(p).all() or not np.isfinite(r.as_quat()).all():
                continue
            if ns - self.last > 250_000_000:
                self.history.clear()
            self.last = ns
            self.history.append((ns, p, r))
            while len(self.history) > 2 and ns - self.history[1][0] >= 100_000_000:
                self.history.popleft()
            old, prev, rot = self.history[0]
            dt = (ns - old) * 1e-9
            if dt < 0.05:
                return
            out = Odometry()
            out.header.stamp = msg.header.stamp
            out.header.frame_id, out.child_frame_id = "odom", "base_link"
            pose, twist = out.pose.pose, out.twist.twist
            pose.position.x, pose.position.y, pose.position.z = p.tolist()
            q = pose.orientation
            q.x, q.y, q.z, q.w = r.as_quat().tolist()
            # The source reports chest velocity. Differentiate the transformed base instead.
            v, w = twist.linear, twist.angular
            v.x, v.y, v.z = (r.inv().apply(p - prev) / dt).tolist()
            w.x, w.y, w.z = ((rot.inv() * r).as_rotvec() / dt).tolist()
            tf = TransformStamped()
            tf.header, tf.child_frame_id = out.header, out.child_frame_id
            t = tf.transform.translation
            t.x, t.y, t.z = p.tolist()
            tf.transform.rotation = q
            if self.emit is None:
                self.publisher.publish(out)
                self.broadcaster.sendTransform(tf)
            else:
                self.emit(out, tf)
            return
