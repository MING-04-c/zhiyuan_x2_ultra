#!/usr/bin/env python3
"""Publish the X2 Ultra-N cameras from the same scene and joint state as the LiDAR."""

from pathlib import Path

import cv2
import mujoco
import numpy as np
import rclpy
import yaml
from geometry_msgs.msg import TransformStamped
from rclpy.node import Node
from rclpy.qos import DurabilityPolicy, QoSProfile
from rclpy.time import Time
from sensor_msgs.msg import CameraInfo, CompressedImage, Image, NavSatFix, NavSatStatus
from std_msgs.msg import Header
from tf2_ros import StaticTransformBroadcaster, TransformBroadcaster

from sim_model import NANOSECONDS, ROBOT_DIR, RobotPose, mount, quat_msg, quaternion, robot_description


SENSOR_PREFIX = '/aima/hal/sensor/'
OPTICAL_TO_OPENGL = np.diag([1.0, -1.0, -1.0])
STEREO_BASELINE = 0.060  # Nominal until the unit's left-to-right calibration is supplied.


class Camera:
    def __init__(self, node, spec, name, frame, topic, mount_pose, resolution, fov, hz,
                 calibration, *, info_name='camera_info', image_name='rgb_image', depth=False,
                 projection_offset=0.0, info_hz=1):
        self.name = name
        self.frame = frame
        self.period = round(NANOSECONDS / hz)
        self.info_period = round(NANOSECONDS / info_hz)
        self.depth = depth
        self.last_slot = -1
        self.last_info = 0

        self.width = int(calibration.get('image_width', resolution[0]))
        self.height = int(calibration.get('image_height', resolution[1]))
        fx, fy = np.array([self.width, self.height]) / (2 * np.tan(np.deg2rad(fov) / 2))
        default_k = [fx, 0, self.width / 2, 0, fy, self.height / 2, 0, 0, 1]
        k = np.array(calibration.get('K', default_k), dtype=float).reshape(3, 3)
        distortion = np.asarray(calibration.get('D', [0.0] * 5), dtype=float).ravel()
        fisheye = calibration.get('model_type') == 'KANNALA_BRANDT'
        if fisheye and 'D' not in calibration:
            distortion = np.zeros(4)
        if (min(self.width, self.height) <= 0 or min(k[0, 0], k[1, 1]) <= 0
                or not np.isfinite(k).all() or not np.isfinite(distortion).all()):
            raise ValueError(f'Invalid camera calibration for {name}')

        self.remap = None
        if np.any(distortion):
            pixels = np.indices((self.height, self.width), dtype=np.float32)[::-1]
            pixels = np.ascontiguousarray(pixels.transpose(1, 2, 0)).reshape(-1, 1, 2)
            undistort = cv2.fisheye.undistortPoints if fisheye else cv2.undistortPoints
            self.remap = undistort(pixels, k, distortion, P=k).reshape(self.height, self.width, 2)
        parent, position, axes = mount_pose
        spec.body(parent).add_camera(
            name=name, pos=position, quat=quaternion(axes @ OPTICAL_TO_OPENGL),
            resolution=[self.width, self.height], sensor_size=[1, 1],
            focal_pixel=[k[0, 0], k[1, 1]],
            principal_pixel=[k[0, 2] - self.width / 2, self.height / 2 - k[1, 2]],
        )

        info_qos = QoSProfile(depth=1, durability=DurabilityPolicy.TRANSIENT_LOCAL)
        if depth or info_name == 'rgb_camera_info':
            info_qos = QoSProfile(depth=3)
        self.info_pub = node.create_publisher(CameraInfo, f'{topic}/{info_name}', info_qos)
        self.image_pub = node.create_publisher(Image, f'{topic}/{image_name}', info_qos)
        self.jpeg_pub = None if depth else node.create_publisher(CompressedImage, f'{topic}/{image_name}/compressed', info_qos)
        p = np.column_stack((k, [-k[0, 0] * projection_offset, 0, 0]))
        self.info = CameraInfo(width=self.width, height=self.height, k=k.ravel().tolist(),
                               p=p.ravel().tolist(), r=np.eye(3).ravel().tolist(),
                               distortion_model='equidistant' if fisheye else 'plumb_bob',
                               d=distortion.tolist())

    def publish(self, stamp, value, renderer, data):
        header = Header(frame_id=self.frame, stamp=stamp)
        if value - self.last_info >= self.info_period:
            self.info.header = header
            self.info_pub.publish(self.info)
            self.last_info = value
        slot = value // self.period
        if slot == self.last_slot:
            return
        self.last_slot = slot
        raw = self.image_pub.get_subscription_count() > 0
        jpeg = self.jpeg_pub is not None and self.jpeg_pub.get_subscription_count() > 0
        if not raw and not jpeg:
            return
        view = renderer(self.width, self.height)
        if self.depth:
            view.enable_depth_rendering()
        else:
            view.disable_depth_rendering()
        view.update_scene(data, camera=self.name)
        pixels = view.render()
        if self.remap is not None:
            pixels = cv2.remap(pixels, self.remap, None, cv2.INTER_NEAREST if self.depth else cv2.INTER_LINEAR)
        if self.depth:
            valid = np.isfinite(pixels) & (pixels >= 0.26) & (pixels <= 20.0)
            depth = np.zeros(pixels.shape, dtype='<u2')
            depth[valid] = np.rint(pixels[valid] * 1000).astype('<u2')
            pixels = depth
        if raw:
            self.image_pub.publish(Image(
                header=header, width=self.width, height=self.height,
                encoding='16UC1' if self.depth else 'rgb8',
                step=self.width * (2 if self.depth else 3), data=pixels.tobytes(),
            ))
        if jpeg:
            ok, encoded = cv2.imencode('.jpg', cv2.cvtColor(pixels, cv2.COLOR_RGB2BGR))
            if ok:
                self.jpeg_pub.publish(CompressedImage(header=header, format='jpeg', data=encoded.tobytes()))


class SimCameras(Node):
    def __init__(self):
        super().__init__('x2_sim_cameras')
        scene = self.declare_parameter('scene_file', str(ROBOT_DIR / 'scene_retail.xml')).value
        path = self.declare_parameter('calibration_file', '').value
        calibration = yaml.safe_load(Path(path).read_text()) if path else {}
        if not isinstance(calibration, dict):
            raise ValueError('Camera calibration must be a YAML mapping')
        urdf = robot_description(self)
        spec = mujoco.MjSpec.from_file(scene)
        stereo_body, stereo_center, stereo_axes = mount(urdf, 'stereo_head_front_joint')
        stereo_left = calibration.get('stereo_left', {})
        relative_rotation = np.array(stereo_left.get('R_l_r', np.eye(3))).reshape(3, 3)
        relative_translation = np.array(stereo_left.get('t_l_r', [-STEREO_BASELINE, 0, 0])).reshape(3)
        # The SDK extrinsic maps coordinates in the left camera to the right camera.
        left_to_right = -relative_rotation.T @ relative_translation
        left_pos = stereo_center - stereo_axes @ (left_to_right * 0.5)
        stereo_mounts = [(stereo_body, left_pos, stereo_axes),
                         (stereo_body, left_pos + stereo_axes @ left_to_right, stereo_axes @ relative_rotation.T)]
        stereo_topics = ['stereo_head_front_left', 'stereo_head_front_right']
        stereo_frames = ['stereo_head_front', 'stereo_head_front_right']
        cameras = [Camera(self, spec, topic, frame, SENSOR_PREFIX + topic, pose, (2048, 1536), (156, 120), 10,
                          calibration.get(f'stereo_{side}', {}),
                          projection_offset=left_to_right[0] if side == 'right' else 0.0)
                   for topic, frame, pose, side in zip(stereo_topics, stereo_frames, stereo_mounts, ('left', 'right'))]
        if 'R_l_r' in stereo_left and 't_l_r' in stereo_left:
            self.rectify_stereo(*cameras, relative_rotation, relative_translation)
        body, position, axes = mount(urdf, 'rgb_head_rear_joint')
        # The SDK example corrects the Ultra-N rear image counter-clockwise.
        rear_mount = body, position, axes @ np.array([[0, 1, 0], [-1, 0, 0], [0, 0, 1]])
        cameras.append(Camera(self, spec, 'rgb_head_rear', 'rgb_head_rear', SENSOR_PREFIX + 'rgb_head_rear',
                              rear_mount, (2048, 1536), (120, 156), 10, calibration.get('head_rear_rgb', {})))
        center = 'rgb_head_front_center'
        cameras.append(Camera(self, spec, center, center, SENSOR_PREFIX + center,
                              mount(urdf, 'rgb_head_center_joint'), (2608, 1960), (110, 80), 30,
                              calibration.get('head_front_rgb', {}), info_hz=1))
        rgbd = 'rgbd_head_front'
        rgb_mount = mount(urdf, 'rgbd_head_front_joint')
        rgb_topic = SENSOR_PREFIX + rgbd
        cameras.extend([
            Camera(self, spec, rgbd, rgbd, rgb_topic, rgb_mount, (1280, 720), (94, 62), 30,
                   calibration.get('head_rgbd_rgb', {}), info_name='rgb_camera_info', info_hz=30),
            Camera(self, spec, 'rgbd_depth_head_front', 'rgbd_depth_head_front', rgb_topic,
                   (rgb_mount[0], rgb_mount[1] + rgb_mount[2] @ np.array([-0.036, 0, 0]), rgb_mount[2]),
                   (1280, 720), (90, 60), 30, calibration.get('head_rgbd_depth', {}),
                   info_name='depth_camera_info', image_name='depth_image', depth=True, info_hz=30),
        ])
        spec.visual.global_.offwidth = max(c.width for c in cameras)
        spec.visual.global_.offheight = max(c.height for c in cameras)
        self.model = spec.compile()
        self.pose = RobotPose(self, self.model, ('waist', 'head'), ('arm', 'leg'))
        self.data = self.pose.data
        self.base_id = self.model.body('pelvis').id
        self.cameras = cameras
        self.renderers = {}
        self.last_stamp = 0
        self.tf = TransformBroadcaster(self)
        self.static_tf = StaticTransformBroadcaster(self)
        self.child_frames = {'stereo_head_front_right', 'rgbd_depth_head_front'}
        mujoco.mj_camlight(self.model, self.data)
        self.static_tf.sendTransform([
            self.relative_camera_tf('stereo_head_front', 'stereo_head_front_left', 'stereo_head_front_right'),
            self.relative_camera_tf(rgbd, rgbd, 'rgbd_depth_head_front'),
        ])
        self.create_timer(1 / 60, self.publish_cameras)
        gnss_qos = QoSProfile(depth=1, durability=DurabilityPolicy.TRANSIENT_LOCAL)
        self.gnss = self.create_publisher(NavSatFix, SENSOR_PREFIX + 'gnss', gnss_qos)
        self.create_timer(1.0, self.publish_indoor_gnss)
        self.get_logger().info('Waiting for MuJoCo pelvis, waist and head. Images render when subscribed.')

    @staticmethod
    def rectify_stereo(left, right, rotation, translation):
        resolution = left.width, left.height
        if resolution != (right.width, right.height) or left.info.distortion_model != right.info.distortion_model:
            raise ValueError('Stereo calibration must use the same image size and lens model on both cameras')
        k_l = np.array(left.info.k).reshape(3, 3)
        k_r = np.array(right.info.k).reshape(3, 3)
        d_l, d_r = np.array(left.info.d), np.array(right.info.d)
        if left.info.distortion_model == 'equidistant':
            r_l, r_r, p_l, p_r, _ = cv2.fisheye.stereoRectify(
                k_l, d_l, k_r, d_r, resolution, rotation, translation, cv2.CALIB_ZERO_DISPARITY)
        else:
            r_l, r_r, p_l, p_r, *_ = cv2.stereoRectify(k_l, d_l, k_r, d_r, resolution,
                                                       rotation, translation, flags=cv2.CALIB_ZERO_DISPARITY)
        for camera, rectified, projection in ((left, r_l, p_l), (right, r_r, p_r)):
            camera.info.r = rectified.ravel().tolist()
            camera.info.p = projection.ravel().tolist()

    def renderer(self, width, height):
        key = width, height
        if key not in self.renderers:
            self.renderers[key] = mujoco.Renderer(self.model, width=width, height=height)
        return self.renderers[key]

    def relative_camera_tf(self, parent_frame, parent_name, child):
        parent = self.data.camera(parent_name)
        view = self.data.camera(child)
        world_to_parent = OPTICAL_TO_OPENGL @ parent.xmat.reshape(3, 3).T
        axes = view.xmat.reshape(3, 3) @ OPTICAL_TO_OPENGL
        tf = TransformStamped(header=Header(frame_id=parent_frame, stamp=self.get_clock().now().to_msg()),
                              child_frame_id=child)
        tf.transform.rotation = quat_msg(world_to_parent @ axes)
        translation = tf.transform.translation
        translation.x, translation.y, translation.z = map(float, world_to_parent @ (view.xpos - parent.xpos))
        return tf

    def publish_cameras(self):
        value = self.pose.update()
        if value is None or value == self.last_stamp:
            return
        self.last_stamp = value
        stamp = Time(nanoseconds=value).to_msg()
        mujoco.mj_camlight(self.model, self.data)
        base_position = self.data.xpos[self.base_id]
        world_to_base = self.data.xmat[self.base_id].reshape(3, 3).T
        transforms = []
        for camera in self.cameras:
            if camera.frame in self.child_frames:
                continue
            view = self.data.camera(camera.name)
            axes = view.xmat.reshape(3, 3) @ OPTICAL_TO_OPENGL
            tf = TransformStamped(header=Header(frame_id='base_link', stamp=stamp), child_frame_id=camera.frame)
            tf.transform.rotation = quat_msg(world_to_base @ axes)
            position = tf.transform.translation
            position.x, position.y, position.z = map(float, world_to_base @ (view.xpos - base_position))
            transforms.append(tf)
        self.tf.sendTransform(transforms)
        for camera in self.cameras:
            camera.publish(stamp, value, self.renderer, self.data)

    def publish_indoor_gnss(self):
        self.gnss.publish(NavSatFix(
            header=Header(stamp=self.get_clock().now().to_msg()),
            status=NavSatStatus(status=NavSatStatus.STATUS_NO_FIX),
            latitude=float('nan'), longitude=float('nan'), altitude=float('nan'),
        ))


def main():
    rclpy.init()
    node = SimCameras()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        for renderer in node.renderers.values():
            renderer.close()
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == '__main__':
    main()
