"""Take one paired head RGB-D snapshot from ROS, without issuing robot commands."""

import base64
import io
import sys
import time
from collections import deque

import cv2
import numpy as np
import rclpy
from cv_bridge import CvBridge
from grasp_geometry import register
from rclpy.qos import qos_profile_sensor_data
from rclpy.time import Time
from scipy.spatial.transform import Rotation
from sensor_msgs.msg import CameraInfo, CompressedImage, Image
from tf2_ros import Buffer, TransformException, TransformListener

COLOR = "rgbd_head_front"
DEPTH = "rgbd_depth_head_front"


def matrix(buffer, target, source, stamp):
    t = buffer.lookup_transform(target, source, stamp).transform
    m = np.eye(4)
    q, p = t.rotation, t.translation
    m[:3, :3] = Rotation.from_quat([q.x, q.y, q.z, q.w]).as_matrix()
    m[:3, 3] = [p.x, p.y, p.z]
    return m


def odom_pose(msg, buffer):
    pose = msg.pose.pose
    p, q = pose.position, pose.orientation
    world = np.eye(4)
    world[:3, 3] = [p.x, p.y, p.z]
    world[:3, :3] = Rotation.from_quat([q.x, q.y, q.z, q.w]).as_matrix()
    return (world @ matrix(buffer, msg.child_frame_id, "torso_link", Time.from_msg(msg.header.stamp)))


def calibration(info, image):
    if (
        image is None
        or image.shape[:2] != (info.height, info.width)
        or info.distortion_model not in ("plumb_bob", "rational_polynomial", "")
        or info.binning_x > 1
        or info.binning_y > 1
        or info.roi.x_offset
        or info.roi.y_offset
    ):
        raise ValueError("相机图像、内参分辨率或畸变模型不匹配")
    d = np.array(info.d, dtype=float)
    if d.size not in (0, 4, 5, 8, 12, 14) or not np.isfinite(d).all():
        raise ValueError("畸变参数无效")
    return np.reshape(info.k, (3, 3)), d if d.size else None


def capture(node):
    frames = {name: deque(maxlen=6) for name in ("rgb", "depth")}
    infos = {}
    buffer = Buffer()
    _listener = TransformListener(buffer, node)
    prefix = "/aima/hal/sensor/rgbd_head_front/"
    for name, typ, topic in (
        ("rgb", CompressedImage, "rgb_image/compressed"),
        ("depth", Image, "depth_image"),
        ("kc", CameraInfo, "rgb_camera_info"),
        ("kd", CameraInfo, "depth_camera_info"),
    ):

        def receive(msg, key=name):
            if key in frames:
                ns = Time.from_msg(msg.header.stamp).nanoseconds
                if ns > 0:
                    frames[key].append((ns, msg))
            else:
                infos[key] = msg

        node.create_subscription(typ, prefix + topic, receive, qos_profile_sensor_data)
    deadline = time.monotonic() + 10
    reason = "等待头部彩色、深度和两组相机内参"
    while time.monotonic() < deadline:
        rclpy.spin_once(node, timeout_sec=0.1)
        if len(infos) != 2 or not all(frames.values()):
            continue
        pairs = (
            (abs(c[0] - d[0]), -c[0], c, d)
            for c in frames["rgb"]
            for d in frames["depth"]
        )
        delta, _, (cs, color), (ds, depth) = min(pairs, key=lambda pair: pair[:2])
        if delta > 20_000_000:
            reason = f"彩色与深度时间差 {delta / 1e6:.1f} ms，要求 ≤20 ms"
            continue
        if (
            color.header.frame_id != COLOR
            or depth.header.frame_id not in (COLOR, DEPTH)
            or infos["kc"].header.frame_id != COLOR
            or infos["kd"].header.frame_id not in (COLOR, DEPTH)
        ):
            raise ValueError("头部 RGB-D 坐标系与标定话题不匹配")
        stamp = Time.from_msg(color.header.stamp)
        try:
            extrinsic = matrix(buffer, COLOR, DEPTH, stamp)
        except TransformException:
            reason = f"缺少深度配准外参 {DEPTH} → {COLOR}"
            continue
        optional = {}
        # Keep this RGB-D pair while dynamic TF catches up with its timestamp.
        tf_deadline = time.monotonic() + 0.25
        while not buffer.can_transform("torso_link", COLOR, stamp) and time.monotonic() < tf_deadline:
            rclpy.spin_once(node, timeout_sec=0.03)
        if not buffer.can_transform("torso_link", COLOR, stamp) and time.monotonic() < deadline - 0.5:
            # A camera frame from before the first dynamic TF sample can never be interpolated.
            continue
        for key, frame in (
            ("torso_from_camera", COLOR),
            ("torso_from_left_wrist", "left_wrist_roll_link"),
            ("torso_from_right_wrist", "right_wrist_roll_link"),
            ("torso_from_left_wrist_camera", "rgbd_wrist_left"),
            ("torso_from_right_wrist_camera", "rgbd_wrist_right"),
        ):
            try:
                optional[key] = matrix(buffer, "torso_link", frame, stamp)
            except TransformException:
                pass
        if depth.encoding != "16UC1":
            raise ValueError(f"头部深度编码应为毫米制 16UC1，收到 {depth.encoding}")
        raw = cv2.imdecode(np.frombuffer(color.data, np.uint8), cv2.IMREAD_COLOR)
        z = CvBridge().imgmsg_to_cv2(depth, "passthrough").astype(np.float32) * 0.001
        kc, dc = calibration(infos["kc"], raw)
        kd, dd = calibration(infos["kd"], z)
        rgb, aligned = register(raw, z, kc, dc, kd, dd, extrinsic)
        return dict(
            bgr=rgb,
            depth_m=aligned,
            K=kc,
            rgb_ns=cs,
            depth_ns=ds,
            color_from_depth=extrinsic,
            frame_id=COLOR,
            **optional,
        )
    raise ValueError(reason)


def run_snapshot(capture_frame, name, output=None):
    rclpy.init(args=[])
    node = rclpy.create_node(name)
    try:
        frame = capture_frame(node)
        if output:
            np.savez_compressed(output, **frame)
        else:
            out = io.BytesIO()
            np.savez_compressed(out, **frame)
            print("X2_RGBD " + base64.b64encode(out.getvalue()).decode())
    except (ValueError, RuntimeError, OSError, cv2.error) as exc:
        sys.exit(f"取帧失败：{exc}")
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == "__main__":
    run_snapshot(capture, "x2_grasp_snapshot")
