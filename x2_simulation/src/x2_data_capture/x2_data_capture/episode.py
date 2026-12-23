"""Read X2 ROS 2 recordings locally. No ROS node or publisher is created."""

from array import array
from bisect import bisect_right
from collections import defaultdict
from pathlib import Path

import cv2
import numpy as np
import rosbag2_py as bag
from aimdk_msgs.msg import HandStateArray, JointStateArray
from rclpy.serialization import deserialize_message
from sensor_msgs.msg import CompressedImage, Image, JointState

from .joint_state_bridge import STATE_TOPICS
from .verify_episode import REQUIRED_TOPICS

SECOND = 1_000_000_000
HAND = "/aima/hal/joint/hand/state"
JOINTS = "/joint_states"
POSE = (JOINTS, *STATE_TOPICS.values(), HAND)
SENSORS = ("rgb_head_front_center", "rgbd_head_front", "rgbd_wrist_left", "rgbd_wrist_right")
RGB = tuple(f"/aima/hal/sensor/{s}/rgb_image/compressed" for s in SENSORS)
DEPTH = tuple(f"/aima/hal/sensor/{s}/depth_image" for s in SENSORS[1:])
CAMERAS = ("头部正中", "头部 RGB-D", "左腕", "右腕")


def read_image(topic, data):
    if topic in RGB:
        msg = deserialize_message(data, CompressedImage)
        image = cv2.imdecode(np.frombuffer(msg.data, np.uint8), cv2.IMREAD_COLOR)
        if image is None:
            raise ValueError("无效的压缩图像")
        image = cv2.cvtColor(image, cv2.COLOR_BGR2RGB)
    else:
        msg = deserialize_message(data, Image)
        if msg.encoding not in ("16UC1", "mono16"):
            raise ValueError(f"深度格式 {msg.encoding}")
        depth = np.ndarray(
            (msg.height, msg.width), dtype=">u2" if msg.is_bigendian else "<u2",
            buffer=msg.data, strides=(msg.step, 2),
        )
        sample = depth[::4, ::4]
        valid = sample[sample > 0]
        if not valid.size:
            raise ValueError("深度全零或无有效采样")
        low, high = np.percentile(valid, (2, 98))
        scaled = np.clip((depth.astype(float) - low) * 255 / max(1, high - low), 0, 255)
        image = cv2.applyColorMap(scaled.astype(np.uint8), cv2.COLORMAP_TURBO)[:, :, ::-1]
        image[depth == 0] = 0
    if topic in (RGB[-1], DEPTH[-1]):
        image = cv2.rotate(image, cv2.ROTATE_180)
    return image


def read_positions(topic, data):
    if topic == JOINTS:
        state = deserialize_message(data, JointState)
        return dict(zip(state.name, state.position))
    if topic == HAND:
        hands = deserialize_message(data, HandStateArray)
        return {
            f"{side}_claw_joint": -max(0.0, min(1.0, values[0].position))
            for side, values in (("L", hands.left_hands), ("R", hands.right_hands))
            if values
        }
    return {j.name: j.position for j in deserialize_message(data, JointStateArray).joints}


def open_reader(path):
    reader = bag.SequentialReader()
    reader.open(bag.StorageOptions(uri=str(path), storage_id="mcap"),
                bag.ConverterOptions("", ""))
    return reader


class Episode:
    """Index timestamps only. Keep one decoded sample per selected channel."""

    def __init__(self, path):
        self.path = Path(path)
        if self.path.is_dir():
            files = sorted(self.path.glob("*.mcap"))
            if not files:
                raise ValueError("请选择直接包含 .mcap 文件的录制目录")
            if len(files) > 1 and not (self.path / "metadata.yaml").is_file():
                raise ValueError("此目录包含多个独立录包，请直接选择一个 .mcap 文件")
        else:
            files = [self.path]
        self.times = defaultdict(lambda: array("q"))
        self.files = []
        self.cache = {}
        self.reader = None
        self.current_path = None
        for file in files:
            with file.open("rb") as stream:
                if stream.read(8) != b"\x89MCAP0\r\n":
                    raise ValueError(f"{file.name} 缺少 MCAP 文件头")
            reader = open_reader(file)
            first, last = None, None
            while reader.has_next():
                topic, _, stamp = reader.read_next()
                self.times[topic].append(stamp)
                first = stamp if first is None else min(stamp, first)
                last = stamp if last is None else max(stamp, last)
            if first is not None:
                self.files.append((first, last, file))
        if not self.files:
            raise ValueError("录包内没有消息")
        self.start = min(first for first, _, _ in self.files)
        self.end = max(last for _, last, _ in self.files)
        self.duration = (self.end - self.start) / SECOND
        for topic, stamps in self.times.items():
            if any(a > b for a, b in zip(stamps, stamps[1:])):
                self.times[topic] = array("q", sorted(stamps))
        self.missing = [topic for topic in REQUIRED_TOPICS if topic not in self.times]

    def snapshot(self, offset, depth):
        target = self.start + round(offset * SECOND)
        cameras = (RGB[0], *DEPTH) if depth else RGB
        wanted = {}
        labels = {}
        for topic in (*POSE, *cameras):
            stamps = self.times.get(topic)
            if not stamps:
                labels[topic] = "缺少话题"
                continue
            index = bisect_right(stamps, target) - 1
            if index < 0:
                labels[topic] = "尚无数据"
                continue
            stamp = stamps[index]
            age = (target - stamp) / SECOND
            if age > 1:
                labels[topic] = f"已断流 {age:.1f} 秒"
                continue
            labels[topic] = f"滞后 {age * 1000:.0f} ms"
            wanted[topic] = stamp
        pending = {t: s for t, s in wanted.items() if self.cache.get(t, (None,))[0] != s}
        for first, last, file in self.files:
            needed = {t: s for t, s in pending.items() if first <= s <= last}
            if not needed:
                continue
            if self.current_path != file:
                self.reader = open_reader(file)
                self.current_path = file
            reader = self.reader
            reader.seek(min(needed.values()))
            while needed and reader.has_next():
                topic, raw, stamp = reader.read_next()
                if stamp != needed.get(topic):
                    continue
                try:
                    sample = read_positions(topic, raw) if topic in POSE else read_image(topic, raw)
                except Exception as exc:
                    sample = f"解析失败 · {str(exc).splitlines()[0][:45]}"
                self.cache[topic] = stamp, sample
                del needed[topic]
                del pending[topic]
        positions, images = {}, []
        for topic in wanted:
            if topic in pending:
                labels[topic] = "定位失败"
                continue
            sample = self.cache[topic][1]
            if isinstance(sample, str):
                labels[topic] = sample
            elif topic in POSE:
                positions.update(sample)
        for topic in cameras:
            image = self.cache[topic][1] if topic in wanted and topic not in pending else None
            images.append((image if isinstance(image, np.ndarray) else None, labels[topic]))
        return positions, images, labels
