#!/usr/bin/env python3
"""Record one-key X2 mapping topics, then inspect their timestamps offline."""
import argparse
import csv
from datetime import datetime
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

import numpy as np

from real_mapping import NEAR_LIMIT, e1r_keep_mask

BASE = "/aima/hal/sensor/lidar_chest_front/"
RAW, RAW_IMU = BASE + "lidar_pointcloud", BASE + "imu"
CLOUD, IMU, ODOM = ("/x2_real/" + name for name in ("lidar_rectified", "imu_rectified", "odometry"))
TOPICS = (RAW, RAW_IMU, CLOUD, IMU, ODOM)
MAPS = Path("/workspace/agibot_ws/maps")


def record(root=None):
    MAPS.mkdir(exist_ok=True)
    free = shutil.disk_usage(MAPS).free / 2**30
    print(f"可用空间 {free:.1f} GiB", flush=True)
    if free < 2:
        raise RuntimeError("建议至少留出 2 GiB 再录制 40 秒。")
    if root is None:
        root = Path(tempfile.mkdtemp(prefix=datetime.now().strftime("diag-%Y%m%d-%H%M%S-"), dir=MAPS))
    else:
        root.mkdir()
    bag = root / "bag"
    print(f"诊断目录 {root}", flush=True)
    with (root / "graph.txt").open("w") as graph:
        for topic in TOPICS:
            print(topic, file=graph, flush=True)
            subprocess.run(["ros2", "topic", "info", "-v", topic], stdout=graph, stderr=graph, timeout=10)
        subprocess.run(["ros2", "param", "dump", "/x2_real/spark_fast_lio_node"],
                       stdout=graph, stderr=graph, timeout=10)
    print("等待录包程序显示 Recording...，随后记录约 40 秒。", flush=True)
    # timeout creates a separate process group. The Humble keyboard handler
    # can be suspended by terminal job control before it opens SQLite.
    result = subprocess.run(["timeout", "--signal=INT", "--kill-after=15s", "40s",
                             "ros2", "bag", "record", "-s", "sqlite3", "-o", str(bag),
                             *TOPICS, "/tf", "/tf_static"], stdin=subprocess.DEVNULL)
    if not bag.is_dir() or not any(bag.glob("*.db3")):
        raise RuntimeError(f"未生成录包数据库，退出码 {result.returncode}。诊断目录 {root}")
    if not (bag / "metadata.yaml").is_file():
        raise RuntimeError(f"数据库存在但缺少元数据。可先在副本上执行 ros2 bag reindex {bag}")
    if result.returncode not in (0, 124):
        print(f"录包退出码 {result.returncode}，继续检查已写入的数据。", file=sys.stderr)
    return bag


def recorded_limits(bag):
    graph = bag.parent / "graph.txt"
    if graph.is_file():
        text = graph.read_text()
        limits = [re.search(rf"^\s*{key}:\s*([0-9.]+)\s*$", text, re.M)
                  for key in ("blind", "blind_for_human_pilots")]
        if all(limits):
            return tuple(float(match.group(1)) for match in limits)
    print("缺少录制时的过滤参数，按当前真机配置估算。")
    return NEAR_LIMIT, NEAR_LIMIT


def cloud_stats(msg, raw, blind=NEAR_LIMIT, pilot_limit=NEAR_LIMIT):
    fields = {f.name: f for f in msg.fields}
    def column(name, kind):
        field = fields[name]
        if field.datatype != (8 if kind == "f8" else 7):
            raise ValueError(f"{name} 字段类型异常 {field.datatype}")
        return np.ndarray((msg.height, msg.width), dtype=(">" if msg.is_bigendian else "<") + kind,
                          buffer=msg.data, offset=field.offset,
                          strides=(msg.row_step, msg.point_step)).ravel()

    times = column("timestamp", "f8") if raw else column("time", "f4").astype(float)
    if not len(times) or not np.isfinite(times).all():
        raise ValueError("空点云或无效逐点时间")
    scale = 1e-6 if raw else 1e3
    values = (times - times.min()) * scale if raw else times * scale
    stats = dict(count=len(values), first_ms=values[0], min_ms=values.min(),
                 max_ms=values.max(), last_ms=values[-1], unordered=int(np.any(np.diff(values) < 0)))
    if raw:
        stats.update(raw_min_ns=times.min(), raw_max_ns=times.max())
    else:
        # Reproduce this project's VELO16 no-feature branch with the E1R defaults.
        x, y, z = (column(axis, "f4") for axis in "xyz")
        keep = e1r_keep_mask(x, y, z, blind, pilot_limit)
        kept = values[keep]
        stats["kept"] = len(kept)
        stats["yaw_fallback"] = int(values[-1] <= 0)
        if len(kept) and values[-1] > 0:
            stats.update(kept_last_ms=kept[-1], kept_max_ms=kept.max(),
                         tail_gap_ms=kept.max() - kept[-1], filter_loss_ms=values.max() - kept.max())
    return stats


def analyze(bag):
    import rosbag2_py
    from rclpy.serialization import deserialize_message
    from rosidl_runtime_py.utilities import get_message
    reader = rosbag2_py.SequentialReader()
    reader.open(rosbag2_py.StorageOptions(uri=str(bag), storage_id="sqlite3"),
                rosbag2_py.ConverterOptions("", ""))
    types = {item.name: get_message(item.type) for item in reader.get_all_topics_and_types()
             if item.name in TOPICS}
    limits = recorded_limits(bag)
    print(f"预过滤估算 距离 {limits[0]} m，人员区域 {limits[1]} m")
    rows = {topic: [] for topic in TOPICS}
    last_valid = {}
    while reader.has_next():
        topic, data, received = reader.read_next()
        if topic not in types:
            continue
        msg = deserialize_message(data, types[topic])
        stamp = msg.header.stamp.sec * 10**9 + msg.header.stamp.nanosec
        row = dict(stamp_ns=stamp, received_ns=received, receive_minus_stamp_ms=(received-stamp)/1e6)
        if topic in (RAW, CLOUD):
            if not stamp or not msg.width or not msg.height or not msg.data:
                row.update(invalid=1, count=msg.width * msg.height)
                rows[topic].append(row)
                continue
            row.update(cloud_stats(msg, topic == RAW, *limits))
            if topic == RAW:
                row["min_minus_header_ms"] = (row["raw_min_ns"]-stamp)/1e6
                row["max_minus_header_ms"] = (row["raw_max_ns"]-stamp)/1e6
        elif topic == ODOM:
            pose = msg.pose.pose
            q = pose.orientation
            row.update(x=pose.position.x, y=pose.position.y, z=pose.position.z,
                       yaw_deg=np.degrees(np.arctan2(2*(q.w*q.z+q.x*q.y), 1-2*(q.y*q.y+q.z*q.z))))
        else:
            a, w = msg.linear_acceleration, msg.angular_velocity
            row.update(ax=a.x, ay=a.y, az=a.z, wx=w.x, wy=w.y, wz=w.z)
        if topic in last_valid:
            row["interval_ms"] = (stamp-last_valid[topic])/1e6
        last_valid[topic] = stamp
        rows[topic].append(row)

    output = Path(tempfile.mkdtemp(prefix="timing-", dir=bag.parent))
    print(f"检查结果 {output}")
    for cloud, imu in ((RAW, RAW_IMU), (CLOUD, IMU)):
        stamps = np.sort([r["stamp_ns"] for r in rows[imu]])
        for row in rows[cloud]:
            if row.get("invalid"):
                continue
            start = row["stamp_ns"]
            end = start + round(row["max_ms"]*1e6)
            left = int(np.searchsorted(stamps, start, side="right"))-1
            right = int(np.searchsorted(stamps, end))
            row["imu_bracketed"] = int(left >= 0 and right < len(stamps))
            if row["imu_bracketed"]:
                row["max_imu_gap_ms"] = np.diff(stamps[left:right+1]).max(initial=0)/1e6
    raw_receipts = {r["stamp_ns"]: r["received_ns"] for r in rows[RAW] if not r.get("invalid")}
    for row in rows[CLOUD]:
        if row["stamp_ns"] in raw_receipts:
            row["rectified_delay_ms"] = (row["received_ns"]-raw_receipts[row["stamp_ns"]])/1e6
    for topic, samples in rows.items():
        print(topic, len(samples), "无效", sum(r.get("invalid", 0) for r in samples),
              "有效帧回退", sum(r.get("interval_ms",0)<0 for r in samples))
        if not samples:
            continue
        with (output / (topic.strip("/").replace("/", "_")+".csv")).open("w") as stream:
            writer = csv.DictWriter(stream, fieldnames=list(dict.fromkeys(k for r in samples for k in r)))
            writer.writeheader()
            writer.writerows(samples)
        for field in ("interval_ms", "max_ms", "kept_last_ms", "tail_gap_ms", "filter_loss_ms",
                      "min_minus_header_ms", "rectified_delay_ms", "max_imu_gap_ms"):
            values = [r[field] for r in samples if field in r]
            if values:
                print(" ", field, "P50/P95", np.round(np.percentile(values,[50,95]),3))
    if any(t not in last_valid for t in TOPICS):
        raise RuntimeError("部分话题没有有效消息，请检查上方统计和 graph.txt。")
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bag", nargs="?", type=Path, help="已有 SQLite3 rosbag2 目录，省略时录制 40 秒")
    args = parser.parse_args()
    try:
        analyze(args.bag or record())
    except (RuntimeError, ValueError, OSError, subprocess.SubprocessError) as exc:
        sys.exit(str(exc))
