#!/usr/bin/env python3
"""Adapt the retail MuJoCo sensor streams to the navigation workspace."""

from collections import deque

import mujoco
import numpy as np
import rclpy
from geometry_msgs.msg import TransformStamped
from nav_msgs.msg import Odometry
from rclpy.node import Node
from rclpy.qos import qos_profile_sensor_data
from rclpy.time import Time
from sensor_msgs.msg import Imu, PointCloud2, PointField
from sensor_msgs_py import point_cloud2
from std_msgs.msg import Header
from tf2_ros import StaticTransformBroadcaster, TransformBroadcaster

from sim_model import (MAX_JOINT_AGE, NANOSECONDS, ROBOT_DIR, RobotPose, mount, quat_msg,
                       robot_description, sensor_stamp)


LIDAR_FRAME = 'x2_sim_lidar'
IMU_FRAME = 'x2_sim_lidar_imu'
LIDAR_COLUMNS = 204
LIDAR_ROWS = 128
RAY_GROUPS = np.array([1, 0, 0, 0, 0, 0], dtype=np.uint8)
MIN_RANGE = 0.10
MAX_RANGE = 30.0
SCAN_PERIOD = 0.1
IMU_PERIOD_NS = NANOSECONDS // 200
POINT_FIELDS = [
    PointField(name=name, offset=4 * i, datatype=PointField.FLOAT32, count=1)
    for i, name in enumerate(('x', 'y', 'z', 'intensity', 'time'))
] + [PointField(name='ring', offset=20, datatype=PointField.UINT16, count=1)]


def transform(parent, child, stamp, position, rotation):
    msg = TransformStamped(header=Header(frame_id=parent, stamp=stamp), child_frame_id=child)
    t = msg.transform.translation
    t.x, t.y, t.z = map(float, position)
    msg.transform.rotation = quat_msg(rotation)
    return msg


class SimNavigationBridge(Node):
    def __init__(self):
        super().__init__('x2_sim_navigation_bridge')
        default_scene = str(ROBOT_DIR / 'scene_retail.xml')
        scene = self.declare_parameter('scene_file', default_scene).value
        self.publish_map_odom = self.declare_parameter('publish_map_odom', True).value
        self.model = mujoco.MjModel.from_xml_path(scene)
        # Group 0 contains the retail fixtures and floor. Skip purely visual
        # surfaces such as floor markings and all of the robot's geometry.
        visual_only = (self.model.geom_contype == 0) & (self.model.geom_conaffinity == 0)
        self.model.geom_group[visual_only] = 5
        parent, self.lidar_position, lidar_mount = mount(robot_description(self), 'lidar_chest_front_joint')
        self.torso = self.model.body(parent).id
        self.base = self.model.body('pelvis').id
        # Convert the URDF hardware mount to the course's rectified FLU axes.
        self.lidar_rotation = lidar_mount @ np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]])
        imu_site = self.model.site('imu_1')
        mount_to_chest_imu = np.empty(9)
        mujoco.mju_quat2Mat(mount_to_chest_imu, imu_site.quat)
        torso_from_imu = mount_to_chest_imu.reshape(3, 3)
        self.imu_arm = torso_from_imu.T @ (self.lidar_position - imu_site.pos)
        self.imu_axes = torso_from_imu.T @ self.lidar_rotation
        self.pose = RobotPose(self, self.model, ('waist',), on_odom=self.on_odom)
        self.data = self.pose.data
        self.ground_geom = mujoco.mj_name2id(self.model, mujoco.mjtObj.mjOBJ_GEOM, 'floor')
        self.retail_floor = mujoco.mj_name2id(self.model, mujoco.mjtObj.mjOBJ_GEOM, 'retail_floor_finish')
        if self.retail_floor < 0:
            self.retail_floor = mujoco.mj_name2id(self.model, mujoco.mjtObj.mjOBJ_GEOM, 'site_floor_pvc')
        yaw, pitch = np.meshgrid(np.deg2rad(np.linspace(-60, 60, LIDAR_COLUMNS)),
                                 np.deg2rad(np.linspace(-45, 45, LIDAR_ROWS)))
        self.rays = np.column_stack((
            (np.cos(pitch) * np.cos(yaw)).ravel(),
            (np.cos(pitch) * np.sin(yaw)).ravel(),
            np.sin(pitch).ravel(),
        ))
        self.rings = np.repeat(np.arange(LIDAR_ROWS, dtype=np.uint16), LIDAR_COLUMNS)
        self.geom_ids = np.empty(len(self.rays), dtype=np.int32)
        self.distances = np.empty(len(self.rays), dtype=np.float64)
        self.last_imu_stamp = 0
        self.imu_window = deque()
        self.last_imu_bucket = -1
        self.last_scan_stamp = 0
        self.odom_pub = self.create_publisher(Odometry, '/odom', 10)
        self.motion_pub = self.create_publisher(Odometry, '/x2_sim/lidar_motion', 10)
        self.imu_pub = self.create_publisher(Imu, '/imu/rectified', 30)
        self.cloud_pub = self.create_publisher(PointCloud2, '/lidar/points_rectified', 10)
        self.obstacle_pub = self.create_publisher(PointCloud2, '/x2_sim/obstacle_points', 10)
        self.lio_cloud_pub = self.create_publisher(PointCloud2, '/x2_sim/lio/points', 10)
        self.tf = TransformBroadcaster(self)
        self.static_tf = StaticTransformBroadcaster(self)
        self.create_subscription(Imu, '/aima/hal/imu/chest/state', self.on_imu, qos_profile_sensor_data)
        self.create_timer(SCAN_PERIOD, self.publish_cloud)
        self.publish_static_transforms()
        self.get_logger().info('Waiting for MuJoCo pelvis odometry and waist joint states for chest LiDAR')

    def publish_static_transforms(self):
        stamp = self.get_clock().now().to_msg()
        transforms = [transform(LIDAR_FRAME, IMU_FRAME, stamp, (0, 0, 0), np.eye(3))]
        if self.publish_map_odom:
            transforms.append(transform('map', 'odom', stamp, (0, 0, 0), np.eye(3)))
        self.static_tf.sendTransform(transforms)

    def on_odom(self, msg, stamp):
        pose = msg.pose.pose
        msg.header.stamp = Time(nanoseconds=stamp).to_msg()
        msg.header.frame_id = 'odom'
        msg.child_frame_id = 'base_link'
        self.odom_pub.publish(msg)
        base_tf = TransformStamped(header=msg.header, child_frame_id=msg.child_frame_id)
        t = base_tf.transform.translation
        t.x, t.y, t.z = pose.position.x, pose.position.y, pose.position.z
        base_tf.transform.rotation = pose.orientation
        self.tf.sendTransform(base_tf)
        waist_stamp, joints = self.pose.groups.get('waist', (0, ()))
        if abs(stamp - waist_stamp) <= MAX_JOINT_AGE:
            # The stationary check needs to see waist motion even with the pelvis stopped.
            # This is a conservative speed bound, used only for the stationary check.
            twist = msg.twist.twist
            angular = np.linalg.norm([twist.angular.x, twist.angular.y, twist.angular.z])
            twist.angular.x = float(angular + sum(abs(velocity) for _, _, velocity in joints))
            twist.angular.y = twist.angular.z = 0.0
            self.motion_pub.publish(msg)

    def on_imu(self, msg):
        value = sensor_stamp(self, msg.header.stamp, self.last_imu_stamp)
        if value is None:
            return
        self.last_imu_stamp = value
        gyro = msg.angular_velocity
        acc = msg.linear_acceleration
        omega = np.array([gyro.x, gyro.y, gyro.z])
        acceleration = np.array([acc.x, acc.y, acc.z])
        if not np.isfinite(omega).all() or not np.isfinite(acceleration).all():
            return
        if self.imu_window and value - self.imu_window[-1][0] > 50_000_000:
            self.imu_window.clear()
        self.imu_window.append((value, omega))
        while len(self.imu_window) > 1 and value - self.imu_window[1][0] >= 20_000_000:
            self.imu_window.popleft()
        bucket = value // IMU_PERIOD_NS
        first, previous_omega = self.imu_window[0]
        if bucket == self.last_imu_bucket or value - first < 15_000_000:
            return
        self.last_imu_bucket = bucket
        alpha = (omega - previous_omega) * (NANOSECONDS / (value - first))
        # Rigid-body acceleration at the virtual IMU inside the LiDAR.
        acceleration += np.cross(alpha, self.imu_arm) + np.cross(omega, np.cross(omega, self.imu_arm))
        gyro.x, gyro.y, gyro.z = map(float, self.imu_axes.T @ omega)
        acc.x, acc.y, acc.z = map(float, self.imu_axes.T @ acceleration)
        orientation = msg.orientation
        q = np.array([orientation.w, orientation.x, orientation.y, orientation.z])
        norm = np.linalg.norm(q)
        if np.isfinite(norm) and norm > 1e-6:
            rotation = np.empty(9)
            mujoco.mju_quat2Mat(rotation, q / norm)
            msg.orientation = quat_msg(rotation.reshape(3, 3) @ self.imu_axes)
        msg.header.stamp = Time(nanoseconds=value).to_msg()
        msg.header.frame_id = IMU_FRAME
        self.imu_pub.publish(msg)

    def publish_cloud(self):
        stamp_value = self.pose.update()
        if stamp_value is None or stamp_value == self.last_scan_stamp:
            return
        self.last_scan_stamp = stamp_value
        stamp = Time(nanoseconds=stamp_value).to_msg()
        torso_rotation = self.data.xmat[self.torso].reshape(3, 3)
        origin = self.data.xpos[self.torso] + torso_rotation @ self.lidar_position
        rotation = torso_rotation @ self.lidar_rotation
        base_rotation = self.data.xmat[self.base].reshape(3, 3)
        base_position = self.data.xpos[self.base]
        self.tf.sendTransform(transform('base_link', LIDAR_FRAME, stamp,
                                       base_rotation.T @ (origin - base_position), base_rotation.T @ rotation))
        directions = (self.rays @ rotation.T).ravel()
        mujoco.mj_multiRay(self.model, self.data, origin, directions, RAY_GROUPS,
                           True, -1, self.geom_ids, self.distances, len(self.rays), MAX_RANGE)
        hit = (self.geom_ids >= 0) & (self.distances >= MIN_RANGE) & (self.distances <= MAX_RANGE)
        if self.ground_geom >= 0 and self.retail_floor >= 0:
            # MuJoCo uses an infinite collision plane. Only return its points
            # over the finite floor shown in the retail layout.
            ground_hits = hit & (self.geom_ids == self.ground_geom)
            floor = self.retail_floor
            ground_points = origin + directions.reshape(-1, 3)[ground_hits] * self.distances[ground_hits, None]
            floor_points = ((ground_points - self.data.geom_xpos[floor])
                            @ self.data.geom_xmat[floor].reshape(3, 3))
            hit[ground_hits] = (np.abs(floor_points[:, :2]) <= self.model.geom_size[floor, :2]).all(axis=1)
        if not np.any(hit):
            return
        local = self.rays[hit] * self.distances[hit, None]
        points = np.zeros(len(local), dtype=point_cloud2.dtype_from_fields(POINT_FIELDS))
        points['x'], points['y'], points['z'] = local.T
        points['ring'] = self.rings[hit]
        header = Header(frame_id=LIDAR_FRAME, stamp=stamp)
        self.cloud_pub.publish(point_cloud2.create_cloud(header, POINT_FIELDS, points))
        if self.obstacle_pub.get_subscription_count():
            obstacle_points = points[self.geom_ids[hit] != self.ground_geom]
            self.obstacle_pub.publish(point_cloud2.create_cloud(header, POINT_FIELDS, obstacle_points))

        # FAST-LIO expects scan-start time and per-point offsets. A raycast
        # captures all returns at the end of this interval.
        points['time'] = SCAN_PERIOD
        scan_start = Time(nanoseconds=stamp_value - int(SCAN_PERIOD * NANOSECONDS)).to_msg()
        lio_header = Header(frame_id=LIDAR_FRAME, stamp=scan_start)
        self.lio_cloud_pub.publish(point_cloud2.create_cloud(lio_header, POINT_FIELDS, points))


def main():
    rclpy.init()
    node = SimNavigationBridge()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == '__main__':
    main()
