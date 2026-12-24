"""Forward the newest ROS camera frame to the desktop reader via stdout."""

import base64
import json
import os
import re
import select
import sys
import time
from collections import deque

import cv2
import numpy as np
import rclpy
from rclpy.executors import ExternalShutdownException
from rclpy.impl.implementation_singleton import rclpy_implementation
from rclpy.qos import DurabilityPolicy, QoSProfile, qos_profile_sensor_data
from sensor_msgs.msg import CameraInfo, CompressedImage, Image
from std_msgs.msg import String

COLOR_INTERVAL = 1 / 24
DEPTH_INTERVAL = 1 / 15
STEREO_INTERVAL = 1 / 8
STEREO_MAX_SKEW_NS = 20_000_000


def fisheye_preview_map(info):
    if (
        info.distortion_model != "equidistant" or len(info.d) != 4
        or info.width <= 0 or info.height <= 0
    ):
        raise ValueError("前视鱼眼标定格式无效")
    k = np.array(info.k).reshape(3, 3)
    d = np.array(info.d)
    r = np.array(info.r).reshape(3, 3)
    p = np.array(info.p).reshape(3, 4)[:, :3].copy()
    if not all(np.isfinite(matrix).all() for matrix in (k, d, r, p)):
        raise ValueError("前视鱼眼标定含无效数值")
    if min(k[0, 0], k[1, 1], p[0, 0], p[1, 1]) <= 0 or np.linalg.det(r) <= 0:
        raise ValueError("前视鱼眼缺少有效的双目校正参数")
    width = min(info.width, 640)
    height = max(1, round(info.height * width / info.width))
    p[0] *= width / info.width
    p[1] *= height / info.height
    return cv2.fisheye.initUndistortRectifyMap(k, d, r, p, (width, height), cv2.CV_16SC2)


def preview_stereo(node):
    frames = {side: deque(maxlen=6) for side in ("left", "right")}
    maps = {}
    calibration = {}
    last_sent = 0.0
    received = {}
    last_report = time.monotonic()

    def receive(msg, side):
        stamp = msg.header.stamp
        stamp_ns = stamp.sec * 1_000_000_000 + stamp.nanosec
        if stamp_ns > 0:
            frames[side].append((stamp_ns, msg.header.frame_id, msg.data))
            received[side] = time.monotonic()

    def receive_info(info, side):
        key = (info.width, info.height, info.distortion_model, info.header.frame_id,
               tuple(info.k), tuple(info.d), tuple(info.r), tuple(info.p))
        if calibration.get(side) == key:
            return
        calibration[side] = key
        try:
            maps[side] = fisheye_preview_map(info)
        except (ValueError, cv2.error) as exc:
            maps.pop(side, None)
            print(json.dumps([{"error": str(exc)}], ensure_ascii=False), flush=True)

    for side in frames:
        prefix = f"/aima/hal/sensor/stereo_head_front_{side}"
        node.create_subscription(
            CompressedImage, prefix + "/rgb_image/compressed",
            lambda msg, side=side: receive(msg, side), qos_profile_sensor_data,
        )
        # Some cameras publish calibration once with transient-local durability.
        for qos in (qos_profile_sensor_data, QoSProfile(
            depth=1, durability=DurabilityPolicy.TRANSIENT_LOCAL
        )):
            node.create_subscription(
                CameraInfo, prefix + "/camera_info",
                lambda info, side=side: receive_info(info, side), qos,
            )

    while rclpy.ok() and not select.select([sys.stdin], [], [], 0)[0]:
        rclpy.spin_once(node, timeout_sec=0.1)
        now = time.monotonic()
        if now - max(last_sent, last_report) >= 3:
            missing = [side + " 图像" for side in frames if now-received.get(side, -1e9) >= 3]
            missing += [side + " 标定" for side in frames if side not in maps]
            detail = "等待 " + "、".join(missing) if missing else "缺少可解码的同步双目帧"
            print(json.dumps([{"error": detail}], ensure_ascii=False), flush=True)
            last_report = now
        if len(maps) != 2 or not all(frames.values()) or now - last_sent < STEREO_INTERVAL:
            continue
        pairs = (
            (left, right) for left in frames["left"] for right in frames["right"]
            if abs(left[0] - right[0]) <= STEREO_MAX_SKEW_NS
        )
        pair = max(pairs, key=lambda items: (min(items[0][0], items[1][0]),
                                             -abs(items[0][0] - items[1][0])), default=None)
        if pair is None:
            continue
        views = []
        for side, (stamp, frame_id, data) in zip(frames, pair):
            frames[side] = deque((frame for frame in frames[side] if frame[0] > stamp), maxlen=6)
            width, height, _, expected_frame, *_ = calibration[side]
            image = cv2.imdecode(np.frombuffer(data, np.uint8), cv2.IMREAD_COLOR)
            if image is None or image.shape[:2] != (height, width) or frame_id != expected_frame:
                continue
            views.append(cv2.remap(image, *maps[side], cv2.INTER_LINEAR))
        if len(views) != 2 or views[0].shape != views[1].shape:
            continue
        ok, jpeg = cv2.imencode(".jpg", cv2.hconcat(views))
        if ok:
            print(json.dumps([{"jpeg": base64.b64encode(jpeg).decode(),
                               "stamps": [frame[0] for frame in pair]}]), flush=True)
            last_sent = now


def preview_depth(node, source):
    from cv_bridge import CvBridge

    bridge = CvBridge()
    latest = None

    def receive(msg):
        nonlocal latest
        if msg.encoding in ("16UC1", "mono16"):
            latest = msg

    subscription = None
    last = time.monotonic()
    enabled = "--paused" not in sys.argv
    while rclpy.ok():
        if select.select([sys.stdin], [], [], 0)[0]:
            commands = os.read(sys.stdin.fileno(), 4096)
            if not commands:
                break
            enabled = commands.splitlines()[-1] == b"on"
        if enabled and subscription is None:
            subscription = node.create_subscription(
                Image, f"/aima/hal/sensor/{source}/depth_image", receive, qos_profile_sensor_data
            )
        elif not enabled and subscription is not None:
            node.destroy_subscription(subscription)
            subscription = None
            latest = None
        rclpy.spin_once(node, timeout_sec=0.1)
        now = time.monotonic()
        if latest is not None and now - last >= DEPTH_INTERVAL:
            image = bridge.imgmsg_to_cv2(latest, "passthrough")
            ok, data = cv2.imencode(".png", image)
            if ok:
                print(json.dumps([{"png": base64.b64encode(data).decode()}]), flush=True)
            latest = None
            last = now


def preview_wrists(node, allow_ssh, rgb_only):
    from cv_bridge import CvBridge

    bridge = CvBridge()
    latest = {}
    last_sent = {}
    topics = {}
    subscriptions = {}
    retry_at = {}
    attempts = {}
    raw = set()
    last_error = {}

    def subscribe(key):
        topic, kind = topics[key]
        if key in raw:
            topic, kind = topic.removesuffix("/compressed"), Image
        subscriptions[key] = node.create_subscription(
            kind, topic, lambda msg: latest.update({key: msg}), qos_profile_sensor_data
        )

    for side in ("left", "right"):
        namespace = f"/aima/hal/sensor/rgbd_wrist_{side}"
        topics[side] = (f"{namespace}/rgb_image/compressed", CompressedImage)
        if not rgb_only:
            topics[f"{side}_depth"] = (f"{namespace}/depth_image", Image)
    for key in topics:
        subscribe(key)
        attempts[key] = 0
        retry_at[key] = time.monotonic() + 6

    def report_frame_error(side, message):
        if last_error.get(side) != message:
            print(json.dumps([{"side": side, "error": message}]), flush=True)
            last_error[side] = message

    def report_errors(message):
        errors = []
        for field in re.split(r" (?=(?:left|right)_(?:rgb|depth)=)", message.data):
            key, _, error = field.partition("=error: ")
            if not error or (rgb_only and key.endswith("_depth")):
                continue
            side = key.removesuffix("_rgb")
            latest.pop(side, None)
            errors.append({"side": side, "error": error})
        if errors:
            print(json.dumps(errors), flush=True)

    node.create_subscription(String, "/x2_data_capture/wrist_status", report_errors, 10)
    discovery_deadline = time.monotonic() + 5 if allow_ssh else None
    wrist_topics = {topic for topic, _ in topics.values()}
    wrist_topics.update(topic.removesuffix("/compressed") for topic, _ in topics.values())
    while rclpy.ok() and not select.select([sys.stdin], [], [], 0)[0]:
        rclpy.spin_once(node, timeout_sec=0.1)
        now = time.monotonic()
        if discovery_deadline is not None and now >= discovery_deadline:
            # Only open the USB devices if there is no onboard ROS camera source.
            if not latest and not any(node.count_publishers(t) for t in wrist_topics):
                return 2
            discovery_deadline = now + 2
        for key, (topic, kind) in topics.items():
            if now < retry_at[key]:
                continue
            primary_count = node.count_publishers(topic)
            node.destroy_subscription(subscriptions.pop(key))
            latest.pop(key, None)
            if kind is CompressedImage and key not in raw and node.count_publishers(topic.removesuffix("/compressed")):
                raw.add(key)
                action = "改订原始彩色图"
            else:
                raw.discard(key)
                action = "重新订阅 " + topic
            subscribe(key)
            attempts[key] += 1
            retry_at[key] = now + min(60, 6 * 2 ** min(attempts[key], 4))
            reason = "有发布端但未收到可用帧" if primary_count else "未发现发布端"
            detail = f"{reason}，第 {attempts[key]} 次恢复：{action}"
            print(json.dumps([{"side": key, "error": detail}]), flush=True)
        frames = []
        for side, msg in tuple(latest.items()):
            color = not side.endswith("_depth")
            interval = COLOR_INTERVAL if color else DEPTH_INTERVAL
            if now - last_sent.get(side, 0) < interval:
                continue
            latest.pop(side)
            if side in raw:
                try:
                    image = bridge.imgmsg_to_cv2(msg, "bgr8")
                    ok, payload = cv2.imencode(".jpg", image)
                except (RuntimeError, ValueError, TypeError, cv2.error) as exc:
                    report_frame_error(side, f"原始图转换失败：{exc}")
                    continue
                if not ok:
                    continue
                field = "jpeg"
            elif color:
                field, payload = "jpeg", bytes(msg.data)
                if not payload or (payload.startswith(b"\xff\xd8") and b"\xff\xd9" not in payload):
                    report_frame_error(side, "彩色压缩帧不完整")
                    continue
            elif msg.encoding in ("16UC1", "mono16"):
                ok, payload = cv2.imencode(".png", bridge.imgmsg_to_cv2(msg, "passthrough"))
                if not ok:
                    continue
                field = "png"
            else:
                continue
            frames.append({"side": side, field: base64.b64encode(payload).decode()})
            last_error.pop(side, None)
            last_sent[side] = now
            attempts[side] = 0
            retry_at[side] = now + 6
        if frames:
            if allow_ssh:
                discovery_deadline = now + 5
            print(json.dumps(frames), flush=True)
    return 0


def main():
    cv2.setNumThreads(1)
    rclpy.init()
    source = sys.argv[1] if len(sys.argv) > 1 else "rgb_head_front_center"
    if source == "--stereo":
        node = rclpy.create_node("x2_preview_stereo")
        try:
            preview_stereo(node)
        except (BrokenPipeError, ExternalShutdownException):
            pass
        finally:
            node.destroy_node()
            rclpy.try_shutdown()
        return
    if source == "--wrists":
        node = rclpy.create_node("x2_preview_wrists")
        try:
            return preview_wrists(node, "--allow-ssh" in sys.argv[2:], "--rgb-only" in sys.argv[2:])
        except (BrokenPipeError, ExternalShutdownException):
            pass
        except rclpy_implementation.RCLError:
            if rclpy.ok():
                raise
        finally:
            node.destroy_node()
            rclpy.try_shutdown()
        return
    if "--depth" in sys.argv[2:]:
        node = rclpy.create_node("x2_preview_head_depth")
        try:
            preview_depth(node, source)
        except BrokenPipeError:
            pass
        finally:
            node.destroy_node()
            rclpy.try_shutdown()
        return
    node = rclpy.create_node(f"x2_preview_{source}")
    topic = f"/aima/hal/sensor/{source}/rgb_image"
    latest = {}

    def compressed(msg):
        latest["jpeg"] = bytes(msg.data)

    subscription = node.create_subscription(
        CompressedImage, topic + "/compressed", compressed, qos_profile_sensor_data
    )
    start = last = time.monotonic()
    raw_sub = None
    try:
        while rclpy.ok():
            if select.select([sys.stdin], [], [], 0)[0]:
                command = os.read(sys.stdin.fileno(), 4096)
                if not command:
                    break
                source = command.decode().splitlines()[-1]
                node.destroy_subscription(subscription)
                if raw_sub is not None:
                    node.destroy_subscription(raw_sub)
                    raw_sub = None
                topic = f"/aima/hal/sensor/{source}/rgb_image"
                latest.clear()
                subscription = node.create_subscription(
                    CompressedImage,
                    topic + "/compressed",
                    compressed,
                    qos_profile_sensor_data,
                )
                start = last = time.monotonic()
            rclpy.spin_once(node, timeout_sec=0.1)
            now = time.monotonic()
            if (
                raw_sub is None
                and now - start > 4
                and "jpeg" not in latest
                and last == start
                and not node.count_publishers(topic + "/compressed")
                and node.count_publishers(topic)
            ):
                from cv_bridge import CvBridge

                bridge = CvBridge()

                def raw(msg, bridge=bridge):
                    image = bridge.imgmsg_to_cv2(msg, "bgr8")
                    ok, data = cv2.imencode(".jpg", image)
                    if ok:
                        latest["jpeg"] = data.tobytes()

                raw_sub = node.create_subscription(
                    Image, topic, raw, qos_profile_sensor_data
                )
            if now - last >= COLOR_INTERVAL and latest:
                print(
                    json.dumps(
                        [
                            {
                                "camera": source,
                                "jpeg": base64.b64encode(latest.pop("jpeg")).decode(),
                            }
                        ]
                    ),
                    flush=True,
                )
                last = now
            elif now - last > 6:
                print("[]", flush=True)
                last = now
    except BrokenPipeError:
        pass
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == "__main__":
    sys.exit(main())
