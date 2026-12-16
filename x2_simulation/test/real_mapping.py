#!/usr/bin/env python3
"""Run a real X2 mapping session, or view a saved map."""

import argparse
from collections import Counter, deque
from datetime import datetime
import fcntl
import math
import os
from pathlib import Path
import re
import shutil
import signal
from statistics import median
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory
import time


WORKSPACE = Path(__file__).resolve().parents[1]
ROS_WORKSPACE = WORKSPACE / "agibot_ws"
MAPS = ROS_WORKSPACE / "maps"
RECTIFIERS = ROS_WORKSPACE / "src/py_examples/py_examples"
E1R_CONFIG = ROS_WORKSPACE / "src/spark-fast-lio/spark_fast_lio/config/robosense-e1r.yaml"
RVIZ_CONFIG = WORKSPACE / "test/real_robot_mapping.rviz"
NAMESPACE = "/x2_real"
RAW_CLOUD = "/aima/hal/sensor/lidar_chest_front/lidar_pointcloud"
RAW_IMU = "/aima/hal/sensor/lidar_chest_front/imu"
CLOUD = f"{NAMESPACE}/lidar_rectified"
IMU = f"{NAMESPACE}/imu_rectified"
REGISTERED = f"{NAMESPACE}/cloud_registered"
ENVIRONMENT = {"ROS_DOMAIN_ID": "0", "ROS_LOCALHOST_ONLY": "0",
               "RMW_IMPLEMENTATION": "rmw_fastrtps_cpp"}


def run_in_container():
    command = ["docker", "exec", "-it", "-w", "/workspace"]
    for name, value in ENVIRONMENT.items():
        command.extend(["-e", f"{name}={value}"])
    command.extend(["x2-sim", "python3", "-u", "/workspace/test/real_mapping.py",
                    *sys.argv[1:]])
    os.execvp(command[0], command)


def load_mapping_environment(entry=__file__):
    overlay = ROS_WORKSPACE / "install/sim_navigation/local_setup.bash"
    if not overlay.is_file():
        raise RuntimeError(f"找不到 {overlay}，请先按 Docker 指南构建建图工作区。")
    setup = '''set -e
source /opt/ros/humble/setup.bash
source "$1"
shift
export X2_REAL_MAPPING_ENV_READY=1
exec "$@"
'''
    os.execvp("bash", ["bash", "-c", setup, "x2-mapping", str(overlay),
                       sys.executable, "-u", str(Path(entry).resolve()), *sys.argv[1:]])


LOG_HINTS = {
    "No Effective Points": "配准无有效点",
    "No point,": "跳过空扫描",
    "Lidar loopback": "雷达时间戳回退",
    "IMU loopback": "IMU 时间戳回退",
    "Discarding invalid lidar frame": "已过滤无效点云",
}


class MappingSession:
    def __init__(self, directory, *, single_source=False):
        self.directory = directory
        self.children = {}
        # Only the rectifiers subscribe to remote sensors in single-source mode.
        topics = (CLOUD, IMU) if single_source else (RAW_CLOUD, RAW_IMU, CLOUD, IMU)
        self.stamps = {topic: deque(maxlen=128) for topic in topics}
        self.invalid = {}
        self.acceleration = deque(maxlen=128)
        self.scan_duration = deque(maxlen=16)
        self.registered = False
        self.previous_pose = None
        self.last_seen = {}
        self.last_stamp = {}
        self.alerts = Counter()
        self.last_alert = {}
        self.log_offsets = {}
        self.next_poll = self.next_status = 0
        self.origin = None

    def alert(self, key, text):
        now = time.monotonic()
        self.alerts[key] += 1
        if now - self.last_alert.get(key, -math.inf) >= 3:
            self.last_alert[key] = now
            print(f"[{datetime.now():%H:%M:%S}] [告警] {key} {text}（累计 {self.alerts[key]}）", flush=True)

    def watch_logs(self):
        for name in self.children:
            with (self.directory / f"{name}.log").open("rb") as log:
                log.seek(self.log_offsets.get(name, 0))
                for raw in log.readlines(65536):
                    if not raw.endswith(b"\n"):
                        break
                    self.log_offsets[name] = self.log_offsets.get(name, 0) + len(raw)
                    line = re.sub(r"\x1b\[[0-9;]*m", "", raw.decode(errors="replace")).strip()
                    match = re.search(r"WARN|ERROR|FATAL|Traceback|No Effective Points|loopback|No point,", line, re.I)
                    if match:
                        detail = line.split("]: ", 1)[-1]
                        kind = re.split(r"[,:(0-9]", detail, 1)[0][:55]
                        hint = next((label for pattern, label in LOG_HINTS.items()
                                     if pattern in detail), kind)
                        self.alert(f"{name}/{match.group()}/{hint}", line[:260])

    def received(self, topic, message):
        now = time.monotonic()
        stamp = message.header.stamp.sec * 1_000_000_000 + message.header.stamp.nanosec
        if topic in self.last_stamp:
            dt = (stamp - self.last_stamp[topic]) / 1e9
            if dt < 0 or dt > (0.2 if topic in (IMU, RAW_IMU) else 1.0):
                self.alert(topic + (" 时间戳回退" if dt < 0 else " 帧间隔过长"), f"{dt:.3f}s")
        self.last_stamp[topic] = stamp
        self.last_seen[topic] = now

    def monitor(self):
        now = time.monotonic()
        if now < self.next_poll:
            return
        self.next_poll = now + 0.25
        self.watch_logs()
        if not self.last_seen:
            return
        ages = []
        for topic, last in self.last_seen.items():
            age = now - last
            if age > (0.5 if topic in (IMU, RAW_IMU) else 1.5):
                self.alert(topic + " 无有效更新", f"已等待 {age:.1f}s")
            status = f"{age:.2f}s" if topic in self.last_stamp else "等首帧"
            ages.append(f"{topic.split('/')[-1]} {status}")
        if now >= self.next_status:
            self.next_status = now + 5
            pose = ""
            if self.previous_pose:
                xyz = self.previous_pose[1]
                pose = f" | XYZ(m) {xyz[0]:.2f} {xyz[1]:.2f} {xyz[2]:.2f} ΔZ {xyz[2]-self.origin[2]:+.2f}m"
            print("[距上次有效接收] " + " | ".join(ages) + pose, flush=True)

    def on_cloud(self, msg):
        if msg.header.frame_id == "x2_real_map" and msg.width and msg.data:
            self.registered = True
            self.received(REGISTERED, msg)
        else:
            self.alert("配准点云异常", msg.header.frame_id)

    def start(self, name, command):
        with (self.directory / f"{name}.log").open("w") as log:
            self.children[name] = subprocess.Popen(
                command, stdout=log, stderr=subprocess.STDOUT, start_new_session=True
            )

    def check_children(self):
        self.monitor()
        for name, child in self.children.items():
            code = child.poll()
            if code is not None:
                log_path = self.directory / f"{name}.log"
                with log_path.open("rb") as log:
                    log.seek(max(0, log_path.stat().st_size - 3000))
                    tail = log.read().decode(errors="replace").splitlines()[-8:]
                raise RuntimeError(f"{name} 已退出（{code}），日志 {log_path}\n" + "\n".join(tail))

    def wait_until(self, node, condition, seconds):
        import rclpy

        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            self.check_children()
            if condition():
                return True
            rclpy.spin_once(node, timeout_sec=0.2)
        self.check_children()
        return condition()

    def sample(self, topic, message):
        stamp = message.header.stamp.sec * 1_000_000_000 + message.header.stamp.nanosec
        frame = message.header.frame_id
        problem = None
        if topic in (RAW_CLOUD, CLOUD) and (not message.data or not message.width or not message.height):
            problem = "空点云，时间戳无效" if stamp <= 0 else "空点云"
        elif stamp <= 0:
            problem = "时间戳无效"
        elif topic == CLOUD:
            time_field = next((item for item in message.fields if item.name == "time"), None)
            if frame != "lidar_chest_front" or time_field is None:
                problem = f"校正点云缺少 time 字段或 frame_id 不符（{frame!r}）"
            elif time_field.datatype == time_field.FLOAT32 and message.width > 1:
                unpack = struct.Struct(">f" if message.is_bigendian else "<f").unpack_from
                indexes = range(0, message.width, max(1, message.width // 24))
                offsets = [unpack(message.data, i * message.point_step + time_field.offset)[0]
                           for i in indexes]
                if all(math.isfinite(value) for value in offsets):
                    self.scan_duration.append(max(offsets) - min(offsets))
        elif topic == IMU:
            vector = message.linear_acceleration
            magnitude = math.hypot(vector.x, vector.y, vector.z)
            if frame != "lidar_imu_chest_front" or not math.isfinite(magnitude) or magnitude == 0:
                problem = f"IMU 加速度无效或 frame_id 不符（{frame!r}）"
            else:
                self.acceleration.append((magnitude, abs(vector.z) / magnitude))
        if problem:
            self.invalid[topic] = problem
            self.alert(topic + " 无效数据", problem)
        elif not self.stamps[topic] or self.stamps[topic][-1] != stamp:
            self.received(topic, message)
            self.stamps[topic].append(stamp)

    def report_sensor_checks(self):
        for topic, stamps in self.stamps.items():
            rate = (len(stamps) - 1) * 1e9 / (stamps[-1] - stamps[0]) if stamps[-1] > stamps[0] else 0
            print(f"  {topic}  {rate:.1f} Hz")
        cloud = self.stamps[CLOUD]
        imu = self.stamps[IMU]
        skew = min(abs(scan - sample) for scan in cloud for sample in imu) / 1e6
        print(f"  两路校正数据最近时间差 {skew:.1f} ms")
        if skew > 150:
            print("  提示：雷达和 IMU 时间差偏大，留意 FAST-LIO 是否能初始化。")
        if not self.scan_duration or not 0 < median(self.scan_duration) < 0.3:
            print("  提示：点云的帧内相对时间采样异常，运动前请检查时间单位。")
        if self.acceleration:
            magnitude = median(item[0] for item in self.acceleration)
            vertical = median(item[1] for item in self.acceleration)
            print(f"  校正 IMU 加速度 {magnitude:.1f} m/s²，竖直分量占比 {vertical:.0%}")
            if not 7 < magnitude < 12 or vertical < 0.8:
                print("  提示：若机器人已静止且站稳，请检查 IMU 方向和单位。")

    def check_odometry(self, message):
        position = message.pose.pose.position
        xyz = (position.x, position.y, position.z)
        now = time.monotonic()
        if not all(map(math.isfinite, xyz)):
            self.alert("里程计坐标无效", str(xyz))
            return
        self.received(f"{NAMESPACE}/odometry", message)
        if self.origin is None:
            self.origin = xyz
        dz = xyz[2] - self.origin[2]
        if abs(dz) > 0.5:
            self.alert("高度变化过大", f"相对初始位置 {dz:+.2f}m，平地请检查漂移")
        if self.previous_pose:
            previous_time, previous_xyz = self.previous_pose
            if now - previous_time < 1 and math.dist(xyz, previous_xyz) > 2:
                self.alert("位姿跳变", "相邻位置相差超过 2 米，请检查 RViz")
        self.previous_pose = (now, xyz)

    def stop(self):
        # Stop the mapper first so its destructor writes the final PCD chunk.
        for name in ("fast_lio", "rviz", "imu", "lidar"):
            child = self.children.get(name)
            if child is None or child.poll() is not None:
                continue
            child.send_signal(signal.SIGINT if name == "fast_lio" else signal.SIGTERM)
            try:
                child.wait(timeout=20 if name == "fast_lio" else 3)
            except subprocess.TimeoutExpired:
                print(f"{name} 未按时退出，终止该进程。已有分片仍保留。", file=sys.stderr)
                child.kill()
                child.wait()


def map_session(directory, capture=None, *, single_source=False):
    import rclpy
    from nav_msgs.msg import Odometry
    from rclpy.qos import qos_profile_sensor_data
    from rclpy.signals import SignalHandlerOptions
    from sensor_msgs.msg import Imu, PointCloud2

    if not os.environ.get("DISPLAY") and not os.environ.get("WAYLAND_DISPLAY"):
        raise RuntimeError("容器没有图形显示。请在桌面终端启动带图形挂载的 x2-sim。")
    rviz = shutil.which("rviz2")
    if rviz is None:
        raise RuntimeError("找不到 rviz2，请使用项目的 ROS 2 Docker 镜像。")
    prefix = subprocess.check_output(["ros2", "pkg", "prefix", "spark_fast_lio"],
                                     text=True, timeout=8).strip()
    mapper = Path(prefix) / "lib/spark_fast_lio/spark_lio_mapping"
    for file in (mapper, E1R_CONFIG, RVIZ_CONFIG, ROS_WORKSPACE / "merge_pcd.py",
                 RECTIFIERS / "pcl_rectifier.py", RECTIFIERS / "imu_rectifier.py"):
        if not file.is_file():
            raise RuntimeError(f"找不到 {file}")

    session = MappingSession(directory, single_source=single_source)
    with (MAPS / ".x2-mapping.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as exc:
            raise RuntimeError("已有一键建图正在运行。请先在原终端结束那一轮。") from exc
        rclpy.init(args=[], signal_handler_options=SignalHandlerOptions.NO)
        node = rclpy.create_node("x2_real_mapping_check")
        error = None
        started = False
        try:
            if session.wait_until(node, lambda: node.count_publishers(REGISTERED) > 0, 3):
                raise RuntimeError(f"{REGISTERED} 已有发布者。请先停止原来的 FAST-LIO。")
            directory.mkdir()
            started = True
            print(f"本次地图目录 {directory}\n保持机器人静止，正在检查传感器。")
            session.start("lidar", [sys.executable, "-u", str(RECTIFIERS / "pcl_rectifier.py"),
                                    "--ros-args", "-r", f"__ns:={NAMESPACE}",
                                    "-r", f"/lidar/points_rectified:={CLOUD}"])
            session.start("imu", [sys.executable, "-u", str(RECTIFIERS / "imu_rectifier.py"),
                                  "--ros-args", "-r", f"__ns:={NAMESPACE}",
                                  "-r", f"/imu/rectified:={IMU}"])
            if single_source:
                print("单路订阅测试。仅校正节点订阅真机原始数据，监测端检查校正输出和配准结果。")
            for topic in session.stamps:
                message_type = PointCloud2 if topic in (RAW_CLOUD, CLOUD) else Imu
                node.create_subscription(
                    message_type, topic, lambda msg, topic=topic: session.sample(topic, msg),
                    qos_profile_sensor_data,
                )
                session.last_seen[topic] = time.monotonic()
            if not session.wait_until(node, lambda: all(len(v) >= 3 for v in session.stamps.values()), 18):
                missing = [f"{key}（{session.invalid.get(key, '未收到足够的有效数据')}）"
                           for key, stamps in session.stamps.items() if len(stamps) < 3]
                raise RuntimeError("传感器检查未通过：\n  " + "\n  ".join(missing))
            session.report_sensor_checks()
            node.create_subscription(PointCloud2, REGISTERED, session.on_cloud, qos_profile_sensor_data)
            session.start("fast_lio", [str(mapper), "--ros-args", "--params-file", str(E1R_CONFIG),
                                       "-r", f"__ns:={NAMESPACE}", "-r", f"lidar:={CLOUD}",
                                       "-r", f"imu:={IMU}",
                                       "-p", "common.map_frame:=x2_real_map",
                                       "-p", "common.lidar_frame:=lidar_chest_front",
                                       "-p", "common.imu_frame:=lidar_imu_chest_front",
                                       "-p", "common.base_frame:=lidar_chest_front",
                                       "-p", "common.visualization_frame:=base",
                                       "-p", "gravity_alignment.enable_gravity_alignment:=false",
                                       "-p", "preprocess.timestamp_unit:=0",
                                       "-p", f"pcd_save.directory:={directory}"])
            session.last_seen[REGISTERED] = time.monotonic()
            if not session.wait_until(node, lambda: session.registered, 30):
                raise RuntimeError(f"FAST-LIO 未输出有效配准点云，请检查 {directory / 'fast_lio.log'}")
            node.create_subscription(Odometry, f"{NAMESPACE}/odometry",
                                     session.check_odometry, qos_profile_sensor_data)
            session.last_seen.setdefault(f"{NAMESPACE}/odometry", time.monotonic())
            session.start("rviz", [rviz, "-d", str(RVIZ_CONFIG)])
            session.wait_until(node, lambda: False, 2)
            if capture is not None:
                capture(session, node)
            else:
                print("已收到配准点云。先在 RViz 确认静止时点云和轨迹稳定，再由现场人员移动。")
                print("采集结束时先让机器人停稳，然后回到本终端按 Ctrl+C 保存地图。", flush=True)
                while True:
                    session.check_children()
                    rclpy.spin_once(node, timeout_sec=0.5)
        except KeyboardInterrupt:
            print("\n结束采集，正在关闭本轮节点并写入地图。")
        except (OSError, RuntimeError) as exc:
            error = exc
        finally:
            previous_handler = signal.signal(signal.SIGINT, signal.SIG_IGN)
            try:
                session.stop()
                if session.alerts:
                    print("本轮告警统计（含重复提示）", session.alerts.most_common(12))
                node.destroy_node()
                rclpy.shutdown()
                if started and any(directory.glob("scans_*.pcd")):
                    subprocess.run([sys.executable, str(ROS_WORKSPACE / "merge_pcd.py"),
                                    str(directory)], check=True)
                    print(f"地图已保存 {directory / 'map_merged.pcd'}")
                    print(f"查看地图 /workspace/test/real_mapping.py view {directory.name}")
                elif started:
                    print(f"本轮没有生成 PCD 分片，日志在 {directory}。", file=sys.stderr)
            finally:
                signal.signal(signal.SIGINT, previous_handler)
        if error:
            raise error


def view_map(directory, together=False):
    import open3d as o3d

    path = directory / "map_merged.pcd"
    if not path.is_file():
        raise RuntimeError(f"找不到已合并的地图 {path}")
    if not os.environ.get("DISPLAY") and not os.environ.get("WAYLAND_DISPLAY"):
        raise RuntimeError("容器没有图形显示，请从桌面终端启动 x2-sim。")
    cloud = o3d.io.read_point_cloud(str(path), remove_nan_points=True, remove_infinite_points=True)
    if cloud.is_empty():
        raise RuntimeError(f"地图里没有可显示的点 {path}")
    if len(cloud.points) > 1_000_000:
        cloud = cloud.voxel_down_sample(0.08)
    title = f"X2 三维地图 · {directory.name}"
    with TemporaryDirectory(prefix="x2-view-runtime-") as runtime:
        old_runtime = os.environ.get("XDG_RUNTIME_DIR")
        if not old_runtime:
            os.environ["XDG_RUNTIME_DIR"] = runtime
        try:
            if not together:
                o3d.visualization.draw_geometries([cloud], window_name=title)
                return
            grid = load_grid(directory)
            windows = []
            try:
                for label, geometry, x in (("3D", cloud, 10), ("2D", grid, 690)):
                    window = o3d.visualization.Visualizer()
                    if not window.create_window(f"X2 {label} - {directory.name}", 660, 600, x, 60):
                        raise RuntimeError("无法创建地图预览窗口")
                    windows.append(window)
                    if not window.add_geometry(geometry):
                        raise RuntimeError(f"无法显示 {label} 地图")
                while windows:
                    for window in windows[:]:
                        if not window.poll_events():
                            window.destroy_window()
                            windows.remove(window)
                        else:
                            window.update_renderer()
                    time.sleep(0.03)
            finally:
                for window in windows:
                    window.destroy_window()
        finally:
            if not old_runtime:
                os.environ.pop("XDG_RUNTIME_DIR", None)


def load_grid(directory):
    import numpy as np
    import open3d as o3d
    from PIL import Image

    path = directory / "projected_map.pgm"
    if not path.is_file():
        raise RuntimeError(f"缺少 {path}，请先运行 real_mapping.py project {directory.name}")
    with Image.open(path) as image:
        return o3d.geometry.Image(np.array(image.convert("RGB")))


def project_map(directory, min_height, max_height, preview=False):
    pcd = directory / "map_merged.pcd"
    if not pcd.is_file():
        raise RuntimeError(f"找不到三维地图 {pcd}")
    if not all(map(math.isfinite, [min_height, max_height])) or min_height >= max_height:
        raise RuntimeError("投影高度必须是有限数值，且最低高度小于最高高度。")
    basename = "projected_map_preview" if preview else "projected_map"
    targets = [directory / f"{basename}.{ext}" for ext in ("pgm", "yaml")]
    # Project in a local ROS graph. The robot's live topics cannot supply this map.
    projection_env = {**os.environ, "ROS_DOMAIN_ID": "94", "ROS_LOCALHOST_ONLY": "1"}
    with (MAPS / ".x2-projection.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as exc:
            raise RuntimeError("已有二维投影正在运行。") from exc
        if any(target.exists() for target in targets):
            raise RuntimeError(f"{basename} 已存在于 {directory}，为保留旧结果已停止导出。")
        with TemporaryDirectory(prefix=".projection-", dir=directory) as scratch:
            log_path = directory / f"{basename}.log"
            launch_args = ["ros2", "launch", "sim_navigation", "course_projection.launch.py",
                           f"pcd:={pcd}", f"min_height:={min_height}", f"max_height:={max_height}"]
            with log_path.open("w") as log:
                launch = subprocess.Popen(launch_args, env=projection_env, stdout=log,
                                          stderr=subprocess.STDOUT, start_new_session=True)
            try:
                output = Path(scratch) / basename
                subprocess.run(["ros2", "run", "nav2_map_server", "map_saver_cli",
                                "-f", str(output), "--free", "0.25", "--occ", "0.65",
                                "--fmt", "pgm", "--ros-args", "-p", "save_map_timeout:=40.0",
                                "-p", "map_subscribe_transient_local:=false", "-r",
                                "map:=/projected_map"], env=projection_env, timeout=50, check=True)
                files = [Path(scratch) / target.name for target in targets]
                if not all(file.is_file() and file.stat().st_size for file in files):
                    raise RuntimeError("地图保存程序没有写出完整的 PGM 和 YAML。")
                for file, target in zip(files, targets):
                    file.replace(target)
            except subprocess.SubprocessError as exc:
                raise RuntimeError(f"二维投影失败，请检查 {log_path}") from exc
            finally:
                if launch.poll() is None:
                    launch.send_signal(signal.SIGINT)
                    try:
                        launch.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        os.killpg(launch.pid, signal.SIGKILL)
                        launch.wait()
    for target in targets:
        print(f"二维地图 {target}")


def main():
    parser = argparse.ArgumentParser(description="X2 真机三维建图和已保存地图预览")
    actions = parser.add_subparsers(dest="action", required=True)
    mapping = actions.add_parser("map", help="检查传感器、运行 FAST-LIO 和 RViz")
    mapping.add_argument("name", nargs="?", help="新地图目录名。省略时用当前日期和时间")
    mapping.add_argument("--single-source", action="store_true",
                         help="监测端只检查校正输出，减少对真机雷达和 IMU 的重复订阅")
    mapping.add_argument("--2d", dest="export_2d", action="store_true",
                         help="合并 PCD 后导出二维栅格，并同时打开三维和二维地图")
    viewer = actions.add_parser("view", help="用 Open3D 打开已保存的 map_merged.pcd")
    viewer.add_argument("name", help="agibot_ws/maps 下的采集目录名")
    viewer.add_argument("--2d", dest="together", action="store_true", help="同时打开三维点云和二维栅格")
    projection = actions.add_parser("project", help="把已保存的 PCD 离线投影成 Nav2 栅格地图")
    projection.add_argument("name", help="agibot_ws/maps 下的采集目录名")
    projection.add_argument("--preview", action="store_true", help="以预览文件名保存")
    for action in (mapping, projection):
        action.add_argument("--min-height", type=float, default=-0.65,
                            help="投影障碍的最低高度（米，使用 PCD 坐标）")
        action.add_argument("--max-height", type=float, default=0.50,
                            help="投影障碍的最高高度（米，使用 PCD 坐标）")
    args = parser.parse_args()
    name = args.name or datetime.now().strftime("x2-real-%Y%m%d-%H%M%S")
    if not re.fullmatch(r"[\w][\w.-]*", name):
        parser.error("地图目录名可使用字母、数字、下划线、点和连字符，并以字母、数字或下划线开头")
    if not Path("/.dockerenv").exists():
        run_in_container()
        return
    os.environ.update(ENVIRONMENT)
    directory = MAPS / name
    if args.action == "view":
        view_map(directory, args.together)
    else:
        if os.environ.get("X2_REAL_MAPPING_ENV_READY") != "1":
            load_mapping_environment()
        if args.action == "project":
            project_map(directory, args.min_height, args.max_height, args.preview)
            return
        MAPS.mkdir(exist_ok=True)
        if directory.exists():
            raise RuntimeError(f"{directory} 已存在，请指定新名字，或省略名字自动生成。")
        map_session(directory, single_source=args.single_source)
        if args.export_2d and (directory / "map_merged.pcd").is_file():
            project_map(directory, args.min_height, args.max_height)
            print(f"同时查看 /workspace/test/real_mapping.py view {name} --2d")
            view_map(directory, True)


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, subprocess.SubprocessError) as exc:
        print(f"错误：{exc}", file=sys.stderr)
        sys.exit(1)
