#!/usr/bin/env python3
"""Independent X2 E1R capture and offline mapping in the Humble container."""
import argparse
import csv
import fcntl
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
BUILD = HERE.parents[1] / "build/x2_loop"
sys.path.insert(0, str(HERE.parents[2] / "test/real_robot"))
sys.path.insert(0, str(BUILD / "python"))
from real_mapping import MAPS, ENVIRONMENT, load_mapping_environment
from capture import SCAN, ODOM, CLOUD, IMU, capture, replay


def install():
    BUILD.mkdir(parents=True, exist_ok=True)
    with (BUILD / "setup.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        with TemporaryDirectory(dir=BUILD) as scratch:
            tmp = Path(scratch)
            if not (BUILD / "python").exists():
                subprocess.run([sys.executable, "-m", "pip", "install", "--no-deps",
                                "--only-binary=:all:", "--target", str(tmp / "python"),
                                "kiss-matcher==1.0.2", "gtsam==4.2"], check=True)
                (tmp / "python").rename(BUILD / "python")
            if not (BUILD / "rays").exists() or (BUILD / "rays").stat().st_mtime < (HERE / "rays.cpp").stat().st_mtime:
                subprocess.run(["g++", "-std=c++17", "-O3", str(HERE / "rays.cpp"),
                                "-loctomap", "-loctomath", "-o", str(tmp / "rays")], check=True)
                (tmp / "rays").replace(BUILD / "rays")


def prepare():
    binary = BUILD / "rays"
    if (not (BUILD / "python").is_dir() or not binary.exists()
            or binary.stat().st_mtime < (HERE / "rays.cpp").stat().st_mtime):
        install()
    import gtsam, kiss_matcher, open3d, rosbag2_py, cv2, yaml
    print("独立依赖检查通过", BUILD, flush=True)


def read_frames(bag, report):
    import numpy as np
    import rosbag2_py as rb
    from nav_msgs.msg import Odometry
    from rclpy.serialization import deserialize_message
    from scipy.spatial.transform import Rotation
    from sensor_msgs.msg import PointCloud2
    from sensor_msgs_py.point_cloud2 import read_points_numpy

    reader = rb.SequentialReader()
    reader.open(rb.StorageOptions(uri=str(bag), storage_id="sqlite3"), rb.ConverterOptions("", ""))
    reader.set_filter(rb.StorageFilter(topics=[SCAN, ODOM]))
    scans, poses = {}, {}
    while reader.has_next():
        topic, data, _ = reader.read_next()
        msg = deserialize_message(data, PointCloud2 if topic == SCAN else Odometry)
        stamp = msg.header.stamp.sec * 10**9 + msg.header.stamp.nanosec
        if stamp <= 0:
            continue
        if topic == SCAN:
            if msg.header.frame_id != "lidar_chest_front":
                raise ValueError("必须使用雷达本体坐标下的去畸变点云")
            points = read_points_numpy(msg, ["x", "y", "z"]).reshape(-1, 3)
            points = points[np.isfinite(points).all(axis=1)]
            points = points[np.linalg.norm(points, axis=1) > .1]
            if len(points):
                scans[stamp] = points
        else:
            if msg.header.frame_id != "x2_real_map" or msg.child_frame_id != "lidar_chest_front":
                raise ValueError("里程计坐标系不匹配")
            p, q = msg.pose.pose.position, msg.pose.pose.orientation
            pose = np.eye(4)
            pose[:3, 3] = [p.x, p.y, p.z]
            pose[:3, :3] = Rotation.from_quat([q.x, q.y, q.z, q.w]).as_matrix()
            if np.isfinite(pose).all():
                poses[stamp] = pose
    times = np.array(sorted(scans.keys() & poses.keys()), dtype=np.int64)
    report.update(scans=len(scans), poses=len(poses), pairs=len(times))
    if len(times) < 5:
        raise ValueError(f"同步帧不足 {report}，请检查录包或使用 replay")
    gaps = np.diff(times) / 1e9
    report.update(max_gap_s=float(gaps.max()), gaps_over_0_5s=int(sum(gaps > .5)))
    print("逐帧同步", report, flush=True)
    if gaps.max() > .5 or len(times) < .95 * max(len(scans), len(poses)):
        print("告警：有效配对有长间隔或缺失，请检查报告和轨迹。", flush=True)
    return times, np.stack([poses[t] for t in times]), [scans[t] for t in times]


def export(work, times, poses, scans, args):
    import cv2
    import numpy as np
    import open3d as o3d
    import yaml
    from scipy.spatial.transform import Rotation
    from backend import cloud, transform

    command = [str(BUILD / "rays"), str(args.low), str(args.high), str(args.range)]
    merged = o3d.geometry.PointCloud()
    batch = []
    with (work / "grid.bin").open("wb") as output, (work / "trajectory.csv").open("w") as path:
        writer = csv.writer(path)
        writer.writerow(["stamp_ns", "x", "y", "z", "qx", "qy", "qz", "qw"])
        with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=output) as rays:
            for i, (time, pose, points) in enumerate(zip(times, poses, scans)):
                origin = pose[:3, 3]
                writer.writerow([time, *origin, *Rotation.from_matrix(pose[:3, :3]).as_quat()])
                world = transform(points, pose).astype("<f4")
                rays.stdin.write(struct.pack("<I3f", len(world), *origin))
                rays.stdin.write(world.tobytes())
                batch.append(world)
                if len(batch) == 50 or i == len(times)-1:
                    merged += cloud(np.vstack(batch)).voxel_down_sample(.05)
                    batch.clear()
            rays.stdin.close()
            if rays.wait():
                raise RuntimeError("逐帧射线投影失败，请检查高度范围和轨迹")
    merged = merged.voxel_down_sample(.05)
    if not o3d.io.write_point_cloud(str(work / "map_merged.pcd"), merged):
        raise OSError("保存 PCD 失败")
    raw = (work / "grid.bin").read_bytes()
    x, y, width, height = struct.unpack_from("<4i", raw)
    pixels = np.frombuffer(raw, dtype=np.uint8, offset=16).reshape(height, width)[::-1]
    (work / "grid.bin").unlink()
    if not np.any(pixels == 254) or not np.any(pixels == 0):
        raise RuntimeError("地图缺少空闲格或障碍格，请检查雷达和高度范围")
    for name in ["projected_map.pgm", "preview.png"]:
        if not cv2.imwrite(str(work / name), pixels):
            raise OSError(f"无法保存 {name}")
    meta = dict(image="projected_map.pgm", mode="trinary", resolution=.05,
                origin=[x/20, y/20, 0.0], negate=0, occupied_thresh=.65, free_thresh=.25)
    (work / "projected_map.yaml").write_text(yaml.safe_dump(meta, sort_keys=False))
    return dict(points=len(merged.points), size=[width,height], free=int((pixels==254).sum()),
                occupied=int((pixels==0).sum()), end_to_start_m=float(np.linalg.norm(poses[-1,:3,3]-poses[0,:3,3])),
                z_span_m=float(np.ptp(poses[:,2,3])))


def publish(target, times, poses, scans, args, report):
    with TemporaryDirectory(dir=target.parent, prefix=".x2-loop-") as tmp:
        work = Path(tmp)
        stats = export(work, times, poses, scans, args)
        (work / "processing.json").write_text(json.dumps({**report, **stats}, indent=2))
        work.chmod(0o755)
        if target.exists():
            raise FileExistsError(target)
        work.rename(target)
        print("已生成", target, stats, flush=True)
        print(f"查看成图  python3 /workspace/test/real_robot/real_mapping.py view {target.name} --2d", flush=True)


def build(bag, name, args):
    from backend import optimize
    baseline = MAPS / (name + "-frames")
    optimized = MAPS / (name + "-loop")
    report = dict(source=str(bag), operation="frame_rays", low=args.low, high=args.high, range=args.range)
    times, poses, scans = read_frames(bag, report)
    publish(baseline, times, poses, scans, args, report)
    report["operation"] = "kiss_gtsam"
    corrected = optimize(times, poses, scans, report)
    (baseline / "loops.json").write_text(json.dumps(report, indent=2))
    if corrected is None:
        print("无可信回环，使用逐帧版。候选记录", baseline / "loops.json")
    else:
        publish(optimized, times, corrected, scans, args, report)


def main():
    parser = argparse.ArgumentParser(description="X2 独立逐帧建图和离线回环")
    sub = parser.add_subparsers(dest="action", required=True)
    sub.add_parser("check", help="准备独立依赖")
    for command, help_text in [("map","真机录包，Ctrl+C 后生成地图"),
                               ("build","直接读取本方案的录包"),
                               ("replay","在独立域中回放校正点云和 IMU，重新运行 FAST-LIO")]:
        action = sub.add_parser(command, help=help_text)
        action.add_argument("name", help="maps 下的目录名，或已有 bag 目录路径")
        if command != "map":
            action.add_argument("-o", "--output", required=True, help="新的地图名称前缀")
        action.add_argument("--low", type=float, default=-.65)
        action.add_argument("--high", type=float, default=.5)
        action.add_argument("--range", type=float, default=12.)
    args = parser.parse_args()
    if not Path("/.dockerenv").exists():
        parser.error("请在 x2-sim 容器内运行")
    if os.environ.get("X2_REAL_MAPPING_ENV_READY") != "1":
        load_mapping_environment(__file__)
    os.environ.update(ENVIRONMENT)
    os.environ.update(OMP_NUM_THREADS="4", OPENBLAS_NUM_THREADS="1")
    if args.action != "map":
        os.environ.update(ROS_LOCALHOST_ONLY="1", ROS_DOMAIN_ID="95")
    prepare()
    if args.action == "check":
        return
    name = args.name if args.action == "map" else args.output
    if not re.fullmatch(r"[\w][\w.-]*", name) or not (-10 < args.low < args.high < 10 and 0 < args.range <= 50):
        parser.error("请检查地图名称、高度和量程")
    MAPS.mkdir(exist_ok=True)
    with (MAPS / ".x2-loop.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            parser.error("已有 x2_loop 任务在运行，请等它完成")
        for suffix in ["", "-frames", "-loop"]:
            if (MAPS / (name+suffix)).exists():
                parser.error(f"{name+suffix} 已存在，请换新名称")
        root = MAPS / name
        if args.action == "map":
            if not os.environ.get("DISPLAY") or shutil.disk_usage(MAPS).free < 3 * 1024**3:
                parser.error("请检查 DISPLAY 和磁盘剩余空间（至少 3 GiB）")
            print("正在准备录包，请保持静止。", flush=True)
            capture(root)
            bag = root / "bag"
        else:
            import yaml
            bag = MAPS / args.name
            if (bag / "bag").is_dir():
                bag = bag / "bag"
            info = yaml.safe_load((bag / "metadata.yaml").read_text())["rosbag2_bagfile_information"]
            topics = {t["topic_metadata"]["name"] for t in info["topics_with_message_count"] if t["message_count"]}
            required = {CLOUD, IMU} if args.action == "replay" else {SCAN, ODOM}
            if not required <= topics:
                parser.error(f"录包缺少 {required-topics}")
            if args.action == "replay":
                replay(bag, root)
                bag = root / "bag"
        build(bag, name, args)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError, subprocess.CalledProcessError, ImportError) as error:
        sys.exit(f"建图失败 {error}")
