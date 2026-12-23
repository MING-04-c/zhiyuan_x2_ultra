"""Capture a metric, rectified left view from the X2 front stereo cameras."""

import argparse
import time
from collections import deque

import cv2
import numpy as np
import rclpy
from rclpy.qos import DurabilityPolicy, QoSProfile, qos_profile_sensor_data
from rclpy.time import Time
from sensor_msgs.msg import CameraInfo, CompressedImage
from tf2_ros import Buffer, TransformException, TransformListener

from grasp_capture import matrix, odom_pose, run_snapshot
from nav_msgs.msg import Odometry
from grasp_geometry import camera, rigid

SIDES = ("left", "right")
FRAMES = ("stereo_head_front", "stereo_head_front_right")
MAX_SKEW_NS = 5_000_000


def projection(info, scale):
    if info.distortion_model != "equidistant" or len(info.d) != 4:
        raise ValueError("前视双目缺少鱼眼标定")
    k = camera(info.k, (info.height, info.width))
    d = np.asarray(info.d, dtype=float)
    if not np.isfinite(d).all():
        raise ValueError("鱼眼畸变参数无效")
    transform = np.eye(4)
    transform[:3, :3] = np.reshape(info.r, (3, 3))
    r = rigid(transform)[:3, :3]
    p = np.reshape(info.p, (3, 4)).copy()
    p[0] *= scale[0]
    p[1] *= scale[1]
    return k, d, r, p


def stereo_depth(left, right, infos):
    if any(
        image is None or image.shape[:2] != (info.height, info.width)
        for image, info in zip((left, right), infos)
    ) or left.shape != right.shape:
        raise ValueError("双目画面与标定尺寸不匹配")
    if np.array_equal(left, right):
        raise ValueError("收到重复的左右目画面，无法测距")
    h, w = left.shape[:2]
    size = (min(w, 1280), round(h * min(w, 1280) / w))
    lp, rp = [projection(info, (size[0] / w, size[1] / h)) for info in infos]
    kl, kr = [camera(params[3][:, :3], size[::-1]) for params in (lp, rp)]
    baseline = -rp[3][0, 3] / kr[0, 0]
    if (
        not .01 < baseline < .3
        or not np.allclose(lp[3][:, 3], 0, atol=1e-5)
        or not np.allclose(rp[3][1:, 3], 0, atol=1e-5)
        or not np.allclose(kl[[0, 1, 1], [0, 0, 1]], kr[[0, 1, 1], [0, 0, 1]])
        or not np.isclose(kl[1, 2], kr[1, 2])
    ):
        raise ValueError("左右目投影矩阵缺少有效的水平基线")
    images, coverage = [], []
    raw_mask = np.ones((h, w), np.uint8)
    for image, (k, d, r, p) in zip((left, right), (lp, rp)):
        maps = cv2.fisheye.initUndistortRectifyMap(k, d, r, p[:, :3], size, cv2.CV_16SC2)
        images.append(cv2.remap(image, *maps, cv2.INTER_LINEAR))
        coverage.append(cv2.remap(raw_mask, *maps, cv2.INTER_NEAREST).astype(bool))
    gray_l, gray_r = [cv2.cvtColor(image, cv2.COLOR_BGR2GRAY) for image in images]
    if np.mean(cv2.absdiff(gray_l, gray_r)) < .25:
        raise ValueError("左右目画面相同，无法测距")
    offset = kl[0, 2] - kr[0, 2]
    minimum = int(np.floor(offset))
    span = int(np.ceil((kl[0, 0] * baseline / .16 + 1) / 16) * 16)

    def match(a, b, start):
        matcher = cv2.StereoSGBM_create(
            minDisparity=start, numDisparities=span, blockSize=5,
            P1=8 * 25, P2=32 * 25, uniquenessRatio=10, speckleWindowSize=70,
            speckleRange=2, disp12MaxDiff=1, mode=cv2.STEREO_SGBM_MODE_SGBM_3WAY,
        )
        return matcher.compute(a, b).astype(np.float32) / 16.0

    d_l = match(gray_l, gray_r, minimum)
    d_r = match(gray_r, gray_l, -minimum - span + 1)
    y, x = np.indices(d_l.shape)
    rx = np.rint(x - d_l).astype(int)
    rx_clipped = np.clip(rx, 0, d_l.shape[1] - 1)
    back = d_r[y, rx_clipped]
    valid = (
        (rx >= 0) & (rx < d_l.shape[1])
        & coverage[0] & coverage[1][y, rx_clipped]
        & (d_l > minimum - 1) & (back > -minimum - span)
        & (np.abs(d_l + back) <= 1.25)
        & ((d_l - offset) >= kl[0, 0] * baseline / 4.0)
    )
    depth = np.full(d_l.shape, np.nan, dtype=np.float32)
    depth[valid] = kl[0, 0] * baseline / (d_l[valid] - offset)
    if valid.sum() < 200:
        raise ValueError("左右目有效视差不足，请检查左右画面、光照和标定")
    raw_from_rect = np.eye(4)
    raw_from_rect[:3, :3] = lp[2].T
    return images[0], depth, kl, raw_from_rect, baseline


def capture(node, require_odom=False):
    cv2.setNumThreads(2)
    frames = {side: deque(maxlen=8) for side in SIDES}
    infos = {}
    odometry = deque(maxlen=150)
    node.create_subscription(Odometry, '/aima/mc/leg_odometry', odometry.append, qos_profile_sensor_data)
    buffer = Buffer()
    listener = TransformListener(buffer, node)

    def receive(msg, side):
        stamp_ns = Time.from_msg(msg.header.stamp).nanoseconds
        if stamp_ns > 0:
            frames[side].append((stamp_ns, msg))

    for side in SIDES:
        prefix = f"/aima/hal/sensor/stereo_head_front_{side}/"
        node.create_subscription(
            CompressedImage, prefix + "rgb_image/compressed",
            lambda msg, side=side: receive(msg, side), qos_profile_sensor_data,
        )
        for qos in (qos_profile_sensor_data, QoSProfile(
            depth=1, durability=DurabilityPolicy.TRANSIENT_LOCAL,
        )):
            node.create_subscription(
                CameraInfo, prefix + "camera_info",
                lambda msg, side=side: infos.update({side: msg}), qos,
            )
    deadline = time.monotonic() + 8
    reason = "等待头前双目左右图和标定"
    while time.monotonic() < deadline:
        rclpy.spin_once(node, timeout_sec=.05)
        if len(infos) != 2 or not all(frames.values()):
            missing = [side+" 图像" for side in SIDES if not frames[side]]
            missing += [side+" 标定" for side in SIDES if side not in infos]
            reason = "等待头前双目 " + "、".join(missing)
            continue
        pairs = sorted(
            ((l, r) for l in frames["left"] for r in frames["right"]
             if abs(l[0] - r[0]) <= MAX_SKEW_NS),
            key=lambda lr: (min(lr[0][0], lr[1][0]), -abs(lr[0][0] - lr[1][0])),
            reverse=True,
        )
        calibration = [infos[side] for side in SIDES]
        if not pairs:
            reason = "缺少时间差不超过 5 ms 的双目帧"
        for pair in pairs:
            if any(msg.header.frame_id != frame or info.header.frame_id != frame
                   for (_, msg), info, frame in zip(pair, calibration, FRAMES)):
                raise ValueError("前视双目帧与相机标定坐标系不一致")
            stamp = Time.from_msg(pair[0][1].header.stamp)
            try:
                torso_from_raw = matrix(buffer, "torso_link", FRAMES[0], stamp)
            except TransformException as exc:
                reason = f"缺少采图时刻的左目到躯干 TF · {exc}"
                continue
            matched = {}
            reason = "等待腿部里程计 /aima/mc/leg_odometry"
            if odometry:
                distance = lambda m: abs(Time.from_msg(m.header.stamp).nanoseconds - pair[0][0])
                odom = min(odometry, key=distance)
                gap = distance(odom)
                if gap <= 50_000_000:
                    try:
                        matched = dict(odom_from_torso=odom_pose(odom, buffer),
                                       odom_frame=odom.header.frame_id, odom_gap_ns=gap)
                    except TransformException as exc:
                        reason = f"里程计躯干外参尚未就绪 · {exc}"
                else:
                    reason = f"双目与最近腿部里程计相差 {gap/1e6:.1f} ms，要求 ≤50 ms"
            if matched or not require_odom:
                break
        else:
            continue
        images = [cv2.imdecode(np.frombuffer(msg.data, np.uint8), cv2.IMREAD_COLOR)
                  for _, msg in pair]
        bgr, depth, k, raw_from_rect, baseline = stereo_depth(*images, calibration)
        result = dict(
            bgr=bgr, depth_m=depth, K=k, rgb_ns=pair[0][0], depth_ns=pair[1][0],
            frame_id="stereo_head_front_rectified", stereo_baseline_m=baseline,
            torso_from_camera=torso_from_raw @ raw_from_rect,
        )
        result.update(matched)
        for side in SIDES:
            for suffix, frame in (("", f"{side}_wrist_roll_link"),
                                  ("_camera", f"rgbd_wrist_{side}"),
                                  ("_optical", f"rgbd_wrist_{side}_color_optical_frame")):
                try:
                    result[f"torso_from_{side}_wrist{suffix}"] = matrix(
                        buffer, "torso_link", frame, stamp,
                    )
                except TransformException:
                    pass
        return result
    raise ValueError(reason)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", help="将配准帧保存为 NPZ")
    parser.add_argument("--prepare-urs", action="store_true", help="执行模式先切换 URS 再取帧")
    parser.add_argument("--require-odom", action="store_true", help="等待同帧腿部里程计后再返回快照")
    args = parser.parse_args()

    def snapshot(node):
        if args.prepare_urs:
            from plan_wrist_observation import prepare_urs
            prepare_urs(node)
        return capture(node, require_odom=args.require_odom)

    run_snapshot(snapshot, "x2_stereo_snapshot", args.output)
