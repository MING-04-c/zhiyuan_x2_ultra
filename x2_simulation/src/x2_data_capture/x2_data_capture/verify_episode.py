"""Count and validate the image/state channels in an X2 MCAP episode."""

import argparse
from collections import Counter
from pathlib import Path

import rosbag2_py


REQUIRED_TOPICS = (
    "/aima/teleop_bridge/vr_data",
    "/aima/hal/joint/arm/state",
    "/aima/hal/joint/arm/command",
    "/aima/hal/joint/hand/state",
    "/aima/hal/joint/hand/command",
    "/aima/hal/joint/head/state",
    "/aima/hal/joint/waist/state",
    "/joint_states",
    "/tf",
    "/tf_static",
    "/aima/hal/sensor/rgb_head_front_center/rgb_image/compressed",
    "/aima/hal/sensor/rgb_head_front_center/camera_info",
    "/aima/hal/sensor/rgbd_head_front/rgb_image/compressed",
    "/aima/hal/sensor/rgbd_head_front/depth_image",
    "/aima/hal/sensor/rgbd_head_front/rgb_camera_info",
    "/aima/hal/sensor/rgbd_head_front/depth_camera_info",
    "/aima/hal/sensor/rgbd_wrist_left/rgb_image/compressed",
    "/aima/hal/sensor/rgbd_wrist_left/depth_image",
    "/aima/hal/sensor/rgbd_wrist_right/rgb_image/compressed",
    "/aima/hal/sensor/rgbd_wrist_right/depth_image",
)


def inspect_bag(path):
    reader = rosbag2_py.SequentialReader()
    reader.open(
        rosbag2_py.StorageOptions(uri=str(path), storage_id="mcap"),
        rosbag2_py.ConverterOptions("", ""),
    )
    counts = Counter()
    first_stamp = None
    last_stamp = None
    while reader.has_next():
        topic, _serialized, stamp = reader.read_next()
        counts[topic] += 1
        first_stamp = stamp if first_stamp is None else min(first_stamp, stamp)
        last_stamp = stamp if last_stamp is None else max(last_stamp, stamp)
    return counts, first_stamp, last_stamp


def main(args=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bag", type=Path)
    parsed = parser.parse_args(args)
    if not parsed.bag.exists():
        parser.error(f"MCAP episode does not exist: {parsed.bag}")

    try:
        counts, first_stamp, last_stamp = inspect_bag(parsed.bag)
    except (RuntimeError, ValueError, OSError) as exc:
        parser.exit(2, f"Unable to read MCAP episode: {exc}\n")

    duration = (
        (last_stamp - first_stamp) / 1_000_000_000
        if first_stamp is not None and last_stamp is not None
        else 0.0
    )
    print(f"Episode: {parsed.bag}")
    print(f"Duration: {duration:.2f} s")
    if not counts:
        print("Status: EMPTY")
        return 2

    missing = [topic for topic in REQUIRED_TOPICS if counts[topic] == 0]
    print("\nRecorded channels:")
    for topic in sorted(counts):
        rate = counts[topic] / duration if duration > 0 else 0.0
        print(f"  {counts[topic]:>7}  {rate:>7.2f} msg/s  {topic}")

    if missing:
        print("\nStatus: INCOMPLETE")
        print("No messages were recorded for:")
        for topic in missing:
            print(f"  {topic}")
        return 1

    print("\nStatus: OK · all required camera, arm and gripper channels contain data")
    return 0
