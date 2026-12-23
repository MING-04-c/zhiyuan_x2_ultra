"""Generate a short, deliberately incomplete MCAP for offline viewer checks."""

import math
from pathlib import Path

import cv2
import numpy as np
import rosbag2_py as bag
from rclpy.serialization import serialize_message
from sensor_msgs.msg import CompressedImage, Image, JointState

from .episode import DEPTH, JOINTS, RGB, SECOND


def demo_bag(folder):
    path = Path(folder) / "X2-demo"
    if (path / "metadata.yaml").is_file():
        return path
    writer = bag.SequentialWriter()
    writer.open(bag.StorageOptions(uri=str(path), storage_id="mcap"),
                bag.ConverterOptions("cdr", "cdr"))
    types = {JOINTS: "JointState", **dict.fromkeys(RGB, "CompressedImage"),
             **dict.fromkeys(DEPTH, "Image")}
    for topic, kind in types.items():
        writer.create_topic(bag.TopicMetadata(
            name=topic, type="sensor_msgs/msg/" + kind, serialization_format="cdr"
        ))
    for frame in range(81):
        ns = 1000 * SECOND + frame * (SECOND // 10)
        reach = (1 - math.cos(frame * math.pi / 40)) / 2
        opening = max(0.05, 1 - 1.4 * reach)
        joints = JointState()
        for side, sign in (("left", 1), ("right", -1)):
            for part, value in zip(
                ("shoulder_pitch", "shoulder_roll", "shoulder_yaw", "elbow",
                 "wrist_yaw", "wrist_pitch", "wrist_roll"),
                (-reach * 0.7, sign * 0.22, 0.0, -reach, 0.0, reach * 0.3, 0.0),
            ):
                joints.name.append(f"{side}_{part}_joint")
                joints.position.append(value)
        joints.name.extend(["L_claw_joint", "R_claw_joint"])
        joints.position.extend([-opening, -opening])
        writer.write(JOINTS, serialize_message(joints), ns)
        for i, topic in enumerate(RGB):
            canvas = np.full((180, 320, 3), (58, 46, 35), np.uint8)
            for x in range(0, 320, 32):
                cv2.line(canvas, (x, 0), (x, 179), (74, 60, 47))
            for y in range(0, 180, 32):
                cv2.line(canvas, (0, y), (319, y), (74, 60, 47))
            center = 160 + (i - 1) * 12
            y = int(120 - 36 * reach)
            cv2.rectangle(canvas, (center - 22, y - 20), (center + 22, y + 20), (64, 158, 247), -1)
            for side in (-1, 1):
                x = center + side * int(28 + 60 * opening)
                cv2.rectangle(canvas, (x - 5, 50), (x + 5, 112), (221, 235, 235), -1)
            cv2.putText(canvas, f"DEMO  {frame/10:.1f}s", (10, 22), 0, 0.5, (245, 245, 245))
            if i == 3:
                canvas = cv2.rotate(canvas, cv2.ROTATE_180)
            color = CompressedImage(format="jpeg", data=cv2.imencode(".jpg", canvas)[1].tobytes())
            writer.write(topic, serialize_message(color), ns)
            if i:
                depth = canvas[:, :, 2].astype(np.uint16) * 4
                msg = Image(width=320, height=180, step=640, encoding="16UC1", data=depth.tobytes())
                writer.write(DEPTH[i - 1], serialize_message(msg), ns)
    del writer
    return path
