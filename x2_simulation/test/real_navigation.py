#!/usr/bin/env python3
"""X2 real sensor localization and guarded Nav2 bringup in the Humble container."""
import argparse
import math
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
from time import monotonic

from real_mapping import ENVIRONMENT, MAPS, RECTIFIERS, ROS_WORKSPACE, load_mapping_environment

HERE = Path(__file__).resolve().parent
CLOUD = "/lidar/points_rectified"
CMD = "/x2_real/nav_cmd_vel"
POSE = "/pcl_pose"


def validate(directory, localize):
    import yaml
    pcd = directory / "map_merged.pcd"
    if not pcd.is_file():
        raise RuntimeError(f"缺少 {pcd}")
    with pcd.open("rb") as stream:
        header = stream.read(4096).split(b"DATA ", 1)
    if len(header) != 2 or not re.search(rb"(?m)^POINTS +[1-9]", header[0]):
        raise RuntimeError("请检查 PCD 文件头和点数")
    if not localize:
        grid = directory / "projected_map.yaml"
        image = directory / "projected_map.pgm"
        if not grid.is_file() or not image.is_file() or not image.stat().st_size:
            raise RuntimeError(f"缺少二维地图，请先运行 python3 {HERE}/real_mapping.py project {directory.name}")
        info = yaml.safe_load(grid.read_text())
        if (not isinstance(info, dict) or not isinstance(info.get("image"), str)
                or (directory / info["image"]).resolve() != image.resolve()):
            raise RuntimeError("YAML 必须引用同目录的 projected_map.pgm")


def run(args, directory):
    import rclpy
    from rclpy.signals import SignalHandlerOptions
    from rclpy.qos import qos_profile_sensor_data
    from rclpy.time import Time
    from geometry_msgs.msg import PoseWithCovarianceStamped
    from nav_msgs.msg import Odometry
    from sensor_msgs.msg import PointCloud2
    from tf2_ros import Buffer, TransformListener
    from ament_index_python.packages import get_package_share_directory
    from lifecycle_msgs.srv import GetState
    from lifecycle_msgs.msg import State
    from nav2_msgs.action import NavigateToPose
    from nav2_msgs.srv import ManageLifecycleNodes
    from rclpy.action import ActionClient

    rclpy.init(args=[], signal_handler_options=SignalHandlerOptions.NO)
    node = rclpy.create_node("x2_navigation_monitor")
    tf = Buffer()
    listener = TransformListener(tf, node)
    action = ActionClient(node, NavigateToPose, "/navigate_to_pose")
    status = node.create_client(GetState, "/bt_navigator/get_state")
    children = {}
    seen = {}
    counts = {}
    last = {}
    local = args.localize
    lidar = "x2_ndt_lidar" if local else "lidar_chest_front"

    def start(name, *cmd):
        print(f"启动 {name}", flush=True)
        children[name] = subprocess.Popen(list(map(str, cmd)), start_new_session=True)

    def record(key, msg):
        stamp = Time.from_msg(msg.header.stamp).nanoseconds
        if stamp <= last.get(key, 0) or abs(node.get_clock().now().nanoseconds - stamp) >= 1_000_000_000:
            return
        if key == "雷达":
            if not msg.data or not msg.width or msg.header.frame_id != lidar:
                return
        else:
            p = msg.pose.pose.position
            if not all(math.isfinite(x) for x in (p.x, p.y, p.z)):
                return
            if key == "里程计" and (msg.header.frame_id != "odom" or msg.child_frame_id != "base_link"):
                return
            if key == "定位" and msg.header.frame_id != "map":
                return
        if monotonic() - seen.get(key, 0) > 1:
            counts[key] = 0
        counts[key] = counts.get(key, 0) + 1
        seen[key] = monotonic()
        last[key] = stamp

    def fresh(key):
        return counts.get(key, 0) >= 3 and monotonic() - seen[key] < 1

    def dynamic(parent, child):
        if not tf.can_transform(parent, child, Time()):
            return False
        stamp = tf.lookup_transform(parent, child, Time()).header.stamp
        return abs(node.get_clock().now().nanoseconds - Time.from_msg(stamp).nanoseconds) < 1e9

    def missing():
        problems = [] if fresh("雷达") else [CLOUD]
        if not local:
            if not fresh("里程计"):
                problems.append(f"{args.odom} (odom → base_link)")
            if not dynamic("odom", "base_link"):
                problems.append("动态 TF odom → base_link")
            if not tf.can_transform("base_link", lidar, Time()):
                problems.append(f"TF base_link → {lidar}")
        return problems

    def ready():
        return not missing() and fresh("定位") and dynamic("map", lidar if local else "odom")

    request = None

    def navigation_active():
        nonlocal request
        if not (action.server_is_ready() and node.count_publishers(CMD) and status.service_is_ready()):
            return False
        if request is None:
            request = status.call_async(GetState.Request())
        if not request.done():
            return False
        active = request.result().current_state.id == State.PRIMARY_STATE_ACTIVE
        request = None
        return active

    def wait(test, seconds=None, guard=False):
        deadline = monotonic() + seconds if seconds else math.inf
        report = monotonic() + 5
        while monotonic() < deadline:
            rclpy.spin_once(node, timeout_sec=0.1)
            for name, child in children.items():
                if child.poll() is not None:
                    raise RuntimeError(f"{name} 已退出，返回码 {child.returncode}")
            if guard and not ready():
                raise RuntimeError(f"定位或传感器超时，退出本次导航。检查 {missing() or 'NDT /pcl_pose 和 map → odom'}")
            if test():
                return True
            if monotonic() > report:
                print("等待 " + "、".join(missing()) if missing() else
                      "NDT 定位持续更新" if ready() else "等待初始位姿、连续 NDT 匹配和 TF", flush=True)
                report = monotonic() + 5
        return False

    try:
        wait(lambda: False, 2)
        for topic in (CLOUD, POSE, CMD, "/map", "/x2_real/cloud_registered"):
            if node.count_publishers(topic):
                raise RuntimeError(f"{topic} 已有发布者，请检查是否重复启动建图或导航")
        if (node.count_subscribers(CMD) or action.server_is_ready()
                or "lifecycle_manager_navigation" in node.get_node_names()):
            raise RuntimeError("已有速度订阅者或导航服务，请先检查已有导航实例")
        if not local and tf.can_transform("map", "odom", Time()):
            raise RuntimeError("已有 map → odom，避免与 NDT 重复发布")
        node.create_subscription(PointCloud2, CLOUD, lambda m: record("雷达", m), qos_profile_sensor_data)
        node.create_subscription(PoseWithCovarianceStamped, POSE, lambda m: record("定位", m), qos_profile_sensor_data)
        if not local:
            node.create_subscription(Odometry, args.odom, lambda m: record("里程计", m), qos_profile_sensor_data)
        start("雷达校正", sys.executable, "-u", RECTIFIERS / "pcl_rectifier.py",
              "--ros-args", "-p", f"output_frame:={lidar}")
        if not wait(lambda: not missing(), 18):
            raise RuntimeError("缺少或过期 " + "、".join(missing()) + "。无里程计可先用 --localize")
        pcd = directory / "map_merged.pcd"
        pkg = Path(get_package_share_directory("lidar_localization_ros2"))
        params = {"map_path": str(pcd), "set_initial_pose": "false", "initial_pose_qw": "1.0",
                  "base_frame_id": lidar if local else "base_link", "enable_debug": "false",
                  "enable_map_odom_tf": str(not local).lower(), "use_odom_tf_prior": str(not local).lower(),
                  "odom_hold_seconds": "0.0", "ndt_resolution": "0.35", "voxel_leaf_size": "0.10",
                  "score_threshold": "0.16", "scan_max_range": "30.0"}
        start("NDT", "ros2", "run", "lidar_localization_ros2", "lidar_localization_node",
              "--ros-args", "--log-level", "warn", "-r", "__node:=lidar_localization", "-r", f"/cloud:={CLOUD}",
              "-r", "/map:=/x2_real/ndt_input", "--params-file", pkg / "param/localization.yaml",
              *[v for k, value in params.items() for v in ("-p", f"{k}:={value}")])
        start("NDT 生命周期", "ros2", "run", "nav2_lifecycle_manager", "lifecycle_manager",
              "--ros-args", "-r", "__node:=x2_ndt_manager", "-p", "autostart:=true",
              "-p", "bond_timeout:=0.0", "-p", "node_names:=[lidar_localization]")
        start("三维底图", "ros2", "run", "pcl_ros", "pcd_to_pointcloud", "--ros-args",
              "-p", f"file_name:={pcd}", "-p", "tf_frame:=map", "-p", "publishing_period_ms:=2000",
              "-r", "cloud_pcd:=/x2_real/saved_map")
        if not args.headless:
            start("RViz", "rviz2", "-d", ROS_WORKSPACE / "src/sim_navigation/rviz/course_localization.rviz",
                  "--ros-args", "-r", "/x2_sim/saved_map:=/x2_real/saved_map")
        print("底图出现后，用 RViz 的 2D Pose Estimate 指定当前位置和朝向。", flush=True)
        wait(ready)
        if local:
            print("仅定位，输出雷达位姿。未启动 Nav2。", flush=True)
            wait(lambda: False)
        start("Nav2", "ros2", "launch", HERE / "x2_navigation.launch.py",
              f"grid:={directory / 'projected_map.yaml'}", f"odometry:={args.odom}")
        if not wait(navigation_active, 60, True):
            raise RuntimeError("Nav2 未就绪，请检查生命周期和速度话题")
        print(f"Nav2 已启动。速度仅输出到 {CMD}，未连接运控。", flush=True)
        wait(lambda: False, guard=True)
    finally:
        signal.signal(signal.SIGINT, signal.SIG_IGN)
        if "Nav2" in children:
            manager = node.create_client(ManageLifecycleNodes, "/lifecycle_manager_navigation/manage_nodes")
            if manager.wait_for_service(timeout_sec=0.5):
                request = ManageLifecycleNodes.Request(command=ManageLifecycleNodes.Request.SHUTDOWN)
                future = manager.call_async(request)
                rclpy.spin_until_future_complete(node, future, timeout_sec=5)
        for name, child in reversed(list(children.items())):
            try:
                if name == "Nav2":
                    # ros2 launch forwards the signal to each managed process.
                    child.send_signal(signal.SIGINT)
                else:
                    os.killpg(child.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
        for child in children.values():
            try:
                child.wait(timeout=6)
            except subprocess.TimeoutExpired:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait()
        node.destroy_node()
        rclpy.shutdown()


def main():
    parser = argparse.ArgumentParser(description="真机 NDT 定位和 Nav2 路径测试，不接管运控")
    parser.add_argument("name", help="maps 下的地图目录名")
    parser.add_argument("--localize", action="store_true", help="仅验证雷达定位，无需里程计和二维图")
    parser.add_argument("--odom", default="/odom", help="真机 Odometry 话题")
    parser.add_argument("--headless", action="store_true", help="由外部 RViz 发布 /initialpose")
    parser.add_argument("--check", action="store_true", help="只检查地图文件")
    args = parser.parse_args()
    if not re.fullmatch(r"[\w][\w.-]*", args.name) or not re.fullmatch(r"/[\w/]+", args.odom):
        parser.error("请提供地图目录名和绝对里程计话题")
    directory = MAPS / args.name
    validate(directory, args.localize)
    if args.check:
        print("地图文件检查通过", directory)
        return
    if not Path("/.dockerenv").exists():
        parser.error("请在 Docker 容器内运行")
    if not args.headless and not os.environ.get("DISPLAY"):
        parser.error("未设置 DISPLAY，请使用图形容器或 --headless")
    os.environ.update(ENVIRONMENT)
    if os.environ.get("X2_REAL_MAPPING_ENV_READY") != "1":
        load_mapping_environment(__file__)
    signal.signal(signal.SIGTERM, signal.default_int_handler)
    run(args, directory)


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        print("已退出导航")
    except (RuntimeError, OSError) as exc:
        sys.exit(f"启动或运行失败：{exc}")
