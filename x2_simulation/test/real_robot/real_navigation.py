#!/usr/bin/env python3
"""X2 real sensor localization and guarded Nav2 bringup in the Humble container."""
import argparse
from collections import deque
import math
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
from tempfile import TemporaryDirectory
from time import monotonic

from real_mapping import ENVIRONMENT, MAPS, RECTIFIERS, ROS_WORKSPACE, load_mapping_environment

HERE = Path(__file__).resolve().parent
CLOUD = "/lidar/points_rectified"
NDT_CLOUD = "/x2_real/ndt_cloud"
CMD = "/x2_real/nav_cmd_vel"
POSE = "/pcl_pose"
# Timing budget for unconnected planning tests only.
PLANNING_MAX_AGE = 3.0
POSE_TIMEOUT = 2.0
WALK_MAX_AGE = 1.0
WALK_MAX_GAP = 0.4


def walk_delays(now_ns, now, last, seen):
    reasons = []
    for key in ("雷达", "定位", "里程计"):
        age = (now_ns - last[key]) / 1e9
        gap = now - seen[key]
        if abs(age) >= WALK_MAX_AGE or gap >= WALK_MAX_GAP:
            reasons.append(f"{key}消息年龄 {age:.3f}s，接收间隔 {gap:.3f}s")
    return reasons


def validate(directory, localize):
    import yaml
    pcd = directory / "map_merged.pcd"
    if not pcd.is_file():
        raise RuntimeError(f"缺少 {pcd}")
    with pcd.open("rb") as stream:
        header = stream.read(4096).split(b"DATA ", 1)
    if len(header) != 2 or not re.search(rb"(?m)^POINTS +[1-9]", header[0]):
        raise RuntimeError("请检查 PCD 文件头和点数")
    grid = directory / "projected_map.yaml"
    if not localize or grid.exists():
        image = directory / "projected_map.pgm"
        if not grid.is_file() or not image.is_file() or not image.stat().st_size:
            raise RuntimeError(f"缺少二维地图，请先运行 python3 {HERE}/real_mapping.py project {directory.name}")
        info = yaml.safe_load(grid.read_text())
        if (not isinstance(info, dict) or not isinstance(info.get("image"), str)
                or (directory / info["image"]).resolve() != image.resolve()):
            raise RuntimeError("YAML 必须引用同目录的 projected_map.pgm")


def grid_status(directory):
    import cv2
    import yaml
    meta = yaml.safe_load((directory / "projected_map.yaml").read_text())
    pixels = cv2.imread(str(directory / "projected_map.pgm"), 0)
    ox, oy, yaw = meta["origin"]
    res = meta["resolution"]

    def lookup(x, y):
        u, v = x - ox, y - oy
        col = math.floor((u * math.cos(yaw) + v * math.sin(yaw)) / res)
        row = pixels.shape[0] - 1 - math.floor((v * math.cos(yaw) - u * math.sin(yaw)) / res)
        if not (0 <= row < pixels.shape[0] and 0 <= col < pixels.shape[1]):
            return "地图外"
        return {0: "占用或禁行", 205: "未知", 254: "空闲"}.get(int(pixels[row, col]), "未分类")

    return lookup


def saved_start(directory, lookup):
    path = directory / "zones.json"
    if not lookup or not path.is_file():
        return None
    try:
        zones = json.loads(path.read_text())
        for zone in reversed(zones):
            if zone["type"] != "start":
                continue
            (x, y), (u, v) = zone["points_m"]
            radius = math.hypot(u - x, v - y)
            if math.isfinite(radius) and radius > 0 and lookup(x, y) == "空闲":
                return x, y, math.atan2(v - y, u - x), radius
            print("起始区无效或中心被占用，请在 RViz 重设。", flush=True)
            break
    except (OSError, ValueError, TypeError, KeyError):
        print("起始区读取失败，请在 RViz 重设。", flush=True)
    return None


def navigation_grid(directory, scratch):
    """Preserve gray 205 as unknown in X2 trinary maps loaded by Nav2."""
    import yaml
    path = directory / "projected_map.yaml"
    if not path.exists():
        return path
    meta = yaml.safe_load(path.read_text())
    if (meta.get("mode") == "trinary" and not meta.get("negate")
            and meta.get("free_thresh", 0) > 50 / 255):
        meta["free_thresh"] = 0.196
        meta["image"] = str((directory / meta["image"]).resolve())
        path = Path(scratch) / "projected_map.yaml"
        path.write_text(yaml.safe_dump(meta))
        if (directory / "zones.json").is_file():
            (Path(scratch) / "zones.json").symlink_to(directory / "zones.json")
    return path


def publish_course_grid(node, grid):
    """Publish the trinary RViz background independently of Nav2 startup."""
    import cv2
    import numpy as np
    import yaml
    from nav_msgs.msg import OccupancyGrid
    from rclpy.qos import QoSProfile, DurabilityPolicy

    meta = yaml.safe_load(grid.read_text())
    if meta.get("mode", "trinary") != "trinary":
        raise RuntimeError("课程 A 的显示底图需要 trinary 格式的 projected_map.yaml")
    pixels = cv2.imread(str(grid.parent / meta["image"]), cv2.IMREAD_GRAYSCALE)
    if pixels is None:
        raise RuntimeError(f"无法读取二维底图 {grid}")
    prob = pixels[::-1].astype(float) / 255
    if not meta.get("negate"):
        prob = 1 - prob
    cells = np.where(prob > meta["occupied_thresh"], 100,
                     np.where(prob < meta["free_thresh"], 0, -1))
    msg = OccupancyGrid()
    msg.header.frame_id = "map"
    msg.header.stamp = msg.info.map_load_time = node.get_clock().now().to_msg()
    msg.info.height, msg.info.width = pixels.shape
    msg.info.resolution = float(meta["resolution"])
    origin = msg.info.origin
    origin.position.x, origin.position.y, yaw = map(float, meta["origin"])
    origin.orientation.z, origin.orientation.w = math.sin(yaw / 2), math.cos(yaw / 2)
    msg.data = cells.ravel().tolist()
    pub = node.create_publisher(OccupancyGrid, "/x2_real/grid",
                                QoSProfile(depth=1, durability=DurabilityPolicy.TRANSIENT_LOCAL))
    pub.publish(msg)
    print(f"【底图已发布】{msg.info.width} × {msg.info.height}，{msg.info.resolution:.3f} 米/格，/x2_real/grid", flush=True)
    return pub


def run(args, directory, grid):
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
    from nav2_msgs.action import NavigateToPose, ComputePathToPose
    from nav2_msgs.srv import ManageLifecycleNodes
    from rclpy.action import ActionClient

    rclpy.init(args=[], signal_handler_options=SignalHandlerOptions.NO)
    node = rclpy.create_node("x2_navigation_monitor")
    tf = Buffer()
    listener = TransformListener(tf, node)
    action = ActionClient(node, NavigateToPose, "/navigate_to_pose")
    planner = ActionClient(node, ComputePathToPose, "/compute_path_to_pose")
    preview_future = None
    status = node.create_client(GetState, "/planner_server/get_state" if args.course_a else "/bt_navigator/get_state")
    target_server = planner if args.course_a else action
    children = {}
    seen = {}
    counts = {}
    last = {}
    local = args.localize
    lidar = "x2_ndt_lidar" if local else "x2_rectified_lidar"

    course = args.course_a
    prior = not (local or course)
    pose_frame = lidar if local else ("base_link" if course else "odom")
    velocity_frame = "leg_odom" if course else "odom"

    def start(name, *cmd):
        print(f"启动 {name}", flush=True)
        children[name] = subprocess.Popen(list(map(str, cmd)), start_new_session=True)

    seed = None
    manual_required = False
    reset_stamp = 0
    pose_xy = None
    tracking_started = False
    located = False
    recovery_since = None
    nav_active = False

    def manual_pose(msg):
        nonlocal seed, manual_required, reset_stamp, located, recovery_since
        if msg.header.frame_id == "map":
            seed = None
            manual_required = False
            reset_stamp = Time.from_msg(msg.header.stamp).nanoseconds
            located = False
            recovery_since = None
            counts["定位"] = 0
            print("收到手动初值，等待新的 NDT 匹配。", flush=True)

    def record(key, msg):
        nonlocal pose_xy
        stamp = Time.from_msg(msg.header.stamp).nanoseconds
        limit = POSE_TIMEOUT if key == "定位" else 1.0
        if stamp <= last.get(key, 0) or abs(node.get_clock().now().nanoseconds - stamp) >= PLANNING_MAX_AGE * 1e9:
            return
        if key == "雷达":
            if not msg.data or not msg.width or msg.header.frame_id != lidar:
                return
        else:
            p = msg.pose.pose.position
            if not all(math.isfinite(x) for x in (p.x, p.y, p.z)):
                return
            if key == "里程计" and (msg.header.frame_id != velocity_frame or msg.child_frame_id != "base_link"):
                return
            if key == "定位":
                if msg.header.frame_id != "map" or stamp <= reset_stamp:
                    return
                pose_xy = (p.x, p.y)
        if monotonic() - seen.get(key, 0) > limit:
            counts[key] = 0
        counts[key] = counts.get(key, 0) + 1
        seen[key] = monotonic()
        last[key] = stamp

    pending_scans = deque(maxlen=4)

    def receive_scan(msg):
        previous = last.get("雷达")
        record("雷达", msg)
        if not local and last.get("雷达") != previous:
            pending_scans.append((monotonic(), msg))

    def deliver_scan():
        # Use only the newest scan with both time-aligned transforms.
        now = monotonic()
        while pending_scans and now - pending_scans[0][0] > 0.3:
            pending_scans.popleft()
        for index in range(len(pending_scans) - 1, -1, -1):
            msg = pending_scans[index][1]
            stamp = Time.from_msg(msg.header.stamp)
            if abs(node.get_clock().now().nanoseconds - stamp.nanoseconds) >= PLANNING_MAX_AGE * 1e9:
                continue
            if (tf.can_transform("base_link", lidar, stamp)
                    and (course or tf.can_transform("odom", "base_link", stamp))):
                ndt_input.publish(msg)
                for _ in range(index + 1):
                    pending_scans.popleft()
                break

    def fresh(key):
        limit = POSE_TIMEOUT if key == "定位" else 1.0
        return counts.get(key, 0) >= 3 and monotonic() - seen[key] < limit

    def dynamic(parent, child):
        if not tf.can_transform(parent, child, Time()):
            return False
        stamp = tf.lookup_transform(parent, child, Time()).header.stamp
        return abs(node.get_clock().now().nanoseconds - Time.from_msg(stamp).nanoseconds) < PLANNING_MAX_AGE * 1e9

    def missing():
        problems = [] if fresh("雷达") else [CLOUD]
        if not local:
            if prior and not fresh("里程计"):
                problems.append(f"{args.odom} ({velocity_frame} → base_link)")
            if prior and not dynamic("odom", "base_link"):
                problems.append("动态 TF odom → base_link")
            if not tf.can_transform("base_link", lidar, Time()):
                problems.append(f"TF base_link → lidar_chest_front → {lidar}")
        return problems

    def location_ready():
        return (not manual_required and fresh("定位")
                and dynamic("map", pose_frame))

    def ready():
        return location_ready() and not missing()

    def report_location():
        nonlocal located, recovery_since
        if not location_ready():
            recovery_since = None
            if located:
                reason = "NDT 位姿未持续更新" if not fresh("定位") else "地图 TF 缺失或过期"
                print(f"【定位中断】{reason}，等待恢复。", flush=True)
                located = False
            return
        if located:
            return
        if recovery_since is None:
            recovery_since = monotonic()
        # Debounce only the status message. Navigation checks still run on every tick.
        if monotonic() - recovery_since < 1.0:
            return
        located = True
        x_now, y_now = pose_xy
        age = (node.get_clock().now().nanoseconds - last["定位"]) / 1e9
        stage = "仅定位模式" if local else ("检查导航条件" if nav_active else "等待 Nav2 就绪")
        print(f"【定位成功】位置 ({x_now:.2f}, {y_now:.2f}) m，连续 {counts['定位']} 帧，"
              f"消息年龄 {age:.2f} 秒。{stage}。", flush=True)

    def timeout_details():
        problems = missing()
        if "定位" in seen:
            gap = monotonic() - seen["定位"]
            age = (node.get_clock().now().nanoseconds - last["定位"]) / 1e9
            problems.append(f"/pcl_pose 距上次有效接收 {gap:.3f}s，消息年龄 {age:.3f}s，连续 {counts['定位']} 帧")
        else:
            problems.append("/pcl_pose 未收到有效定位")
        if tf.can_transform("map", pose_frame, Time()):
            stamp = tf.lookup_transform("map", pose_frame, Time()).header.stamp
            age = (node.get_clock().now().nanoseconds - Time.from_msg(stamp).nanoseconds) / 1e9
            problems.append(f"map → {pose_frame} 时间差 {age:.3f}s")
        else:
            problems.append(f"map → {pose_frame} 不可用")
        return "；".join(problems)

    request = None
    requested_at = 0.0
    nav_ready = False
    walk = None
    reported = set()
    pending_goal = None
    active_goal = None
    goal_result = None
    cancel_request = None

    def check_goal():
        nonlocal pending_goal, active_goal, goal_result, cancel_request
        if pending_goal is not None and pending_goal.done():
            handle = pending_goal.result()
            pending_goal = None
            if handle.accepted:
                active_goal = handle
                goal_result = handle.get_result_async()
                print("Nav2 已接收目标", flush=True)
            else:
                print("Nav2 拒绝目标，请检查定位和地图。", flush=True)
        if goal_result is not None and goal_result.done():
            code = goal_result.result().status
            print("导航结果", {4: "到达", 5: "已取消", 6: "失败"}.get(code, code), flush=True)
            active_goal = goal_result = cancel_request = None
        if active_goal is not None and not nav_ready and cancel_request is None:
            cancel_request = active_goal.cancel_goal_async()
            print("已请求取消本次目标。", flush=True)
        if cancel_request is not None and cancel_request.done() and cancel_request.result().return_code == 1:
            raise RuntimeError("Nav2 拒绝取消目标，停止导航测试")

    lookup = grid_status(directory) if grid.is_file() else None

    def show_base_cell():
        if lookup and tf.can_transform("map", "base_link", Time()):
            p = tf.lookup_transform("map", "base_link", Time()).transform.translation
            print(f"当前机身 ({p.x:.2f}, {p.y:.2f})，静态底图为{lookup(p.x, p.y)}", flush=True)

    def preview_done(future):
        nonlocal preview_future
        preview_future = None
        result = future.result()
        if result.status == 4 and result.result.path.poses:
            print(f"【仅预览】路径共 {len(result.result.path.poses)} 个位姿。" + ("" if course else "行走需重新选目标。"), flush=True)
        else:
            print("【预览失败】请核对起终点、未知格、障碍膨胀和通道连通性。", flush=True)

    def preview_accepted(future):
        nonlocal preview_future
        handle = future.result()
        if not handle.accepted:
            preview_future = None
            print("规划器拒绝预览请求。", flush=True)
            return
        preview_future = handle.get_result_async()
        preview_future.add_done_callback(preview_done)

    def goal_received(msg):
        nonlocal pending_goal, preview_future
        if local:
            print("当前仅定位，点击目标不会启动导航。", flush=True)
        elif course and not nav_ready:
            print("【目标未发送】请等「可以点目标」后重选，旧目标不会自动执行。", flush=True)
        elif not nav_active or not ready():
            print("本次目标未发送，请等导航服务和定位就绪后重新点击。", flush=True)
        else:
            if pending_goal is not None or active_goal is not None or preview_future is not None:
                print("上个目标尚未结束，忽略新目标。", flush=True)
                return
            target = msg.pose.position
            if msg.header.frame_id != "map" or not all(math.isfinite(x) for x in (target.x, target.y)):
                print("目标坐标异常，未发送。", flush=True)
                return
            if not tf.can_transform("map", "base_link", Time()):
                print("等待机身 TF。", flush=True)
                return
            pos = tf.lookup_transform("map", "base_link", Time()).transform.translation
            distance = math.hypot(target.x - pos.x, target.y - pos.y)
            start_cell, end_cell = lookup(pos.x, pos.y), lookup(target.x, target.y)
            print(f"起点 ({pos.x:.2f}, {pos.y:.2f}) {start_cell}，目标 {end_cell}，距离 {distance:.2f} 米", flush=True)
            if course or (args.walk and (not nav_ready or distance > 1.0 or start_cell != "空闲" or end_cell != "空闲")):
                if (course and not nav_ready) or not planner.server_is_ready():
                    print("等待规划器就绪，请稍后重选目标。", flush=True)
                    return
                print("【课程 A】仅计算路径。" if course else "【仅预览】行走要求数据就绪、起终点空闲且距离不超过 1 米。", flush=True)
                preview = ComputePathToPose.Goal()
                preview.goal = msg
                preview_future = planner.send_goal_async(preview)
                preview_future.add_done_callback(preview_accepted)
                return
            if not nav_ready or not action.server_is_ready():
                print("导航尚未就绪，请稍后重选目标。", flush=True)
                return
            if args.walk:
                walk.reset()
            reported.clear()
            p = msg.pose.position
            show_base_cell()
            goal = NavigateToPose.Goal()
            goal.pose = msg
            pending_goal = action.send_goal_async(goal)
            if msg.header.frame_id == "map" and lookup:
                print(f"目标静态底图为{lookup(p.x, p.y)}，实际通行性还取决于代价地图。", flush=True)
            print(f"收到 RViz 目标 ({p.x:.2f}, {p.y:.2f})，等待 Nav2 路径。", flush=True)

    def plan_received(msg):
        if nav_ready and msg.poses and "plan" not in reported:
            print(f"收到 /plan 路径，共 {len(msg.poses)} 个位姿。", flush=True)
            reported.add("plan")

    def velocity_received(msg):
        if walk and active_goal and nav_ready and "plan" in reported:
            walk.receive(msg)
        if nav_ready and "velocity" not in reported and max(
                abs(msg.linear.x), abs(msg.linear.y), abs(msg.angular.z)) > 1e-5:
            print(f"收到非零速度 vx={msg.linear.x:.3f} vy={msg.linear.y:.3f} m/s "
                  f"wz={msg.angular.z:.3f} rad/s" + ("，按住 W 许可行走" if walk else "，未接入行走。"), flush=True)
            reported.add("velocity")

    def navigation_active():
        nonlocal request, requested_at
        if not (target_server.server_is_ready() and status.service_is_ready()):
            return False
        if not course and not node.count_publishers(CMD):
            return False
        now = monotonic()
        if request is not None and not request.done() and now - requested_at > 4:
            status.remove_pending_request(request)
            request = None
        if request is None:
            if now - requested_at < 0.5:
                return False
            requested_at = now
            request = status.call_async(GetState.Request())
        if not request.done():
            return False
        active = request.result().current_state.id == State.PRIMARY_STATE_ACTIVE
        request = None
        return active

    def wait(test, seconds=None):
        deadline = monotonic() + seconds if seconds else math.inf
        report = monotonic() + 5
        while monotonic() < deadline:
            rclpy.spin_once(node, timeout_sec=0.02 if walk else 0.1)
            for name, child in children.items():
                if child.poll() is not None:
                    raise RuntimeError(f"{name} 已退出，返回码 {child.returncode}")
            done = test()
            if tracking_started:
                report_location()
            if done:
                return True
            if monotonic() > report and not (walk and not nav_ready):
                delayed = missing()
                if delayed:
                    print("【传感器或 TF 延迟】等待 " + "、".join(delayed), flush=True)
                elif not located:
                    print("等待定位稳定" if location_ready() else "等待初始位姿、连续 NDT 匹配和 TF", flush=True)
                elif local:
                    print("【定位成功】仅定位模式，位姿持续更新。", flush=True)
                elif not nav_active:
                    if course:
                        stage = "规划器激活" if node.count_publishers("/x2_real/nav_map") else "规划地图服务"
                        print(f"【定位成功】等待{stage}，暂不能点目标。", flush=True)
                    else:
                        print("【定位成功】Nav2 启动中，请等待「可以点目标」。", flush=True)
                elif nav_ready and active_goal is None and pending_goal is None:
                    print("【定位成功 · 导航就绪】可以点目标（2D Goal Pose）。" + ("【行走】按住 W 许可。" if walk else "【仅规划】"), flush=True)
                report = monotonic() + 5
        return False

    try:
        wait(lambda: False, 2)
        exclusive_topics = (CLOUD, NDT_CLOUD, POSE, CMD, "/x2_real/cloud_registered", "/x2_real/saved_map")
        if grid.is_file():
            exclusive_topics += ("/x2_real/grid", "/x2_real/nav_map")
        for topic in exclusive_topics:
            if node.count_publishers(topic):
                raise RuntimeError(f"{topic} 已有发布者，请检查是否重复启动建图或导航")
        if (node.count_subscribers(CMD) or action.server_is_ready() or planner.server_is_ready()
                or "lifecycle_manager_navigation" in node.get_node_names()):
            raise RuntimeError("已有速度订阅者或导航服务，请先检查已有导航实例")
        if not local and tf.can_transform("map", "odom", Time()):
            raise RuntimeError("已有 map → odom，避免与 NDT 重复发布")
        from geometry_msgs.msg import PoseStamped, Twist
        from nav_msgs.msg import Path as NavPath
        node.create_subscription(PoseStamped, "/goal_pose", goal_received, qos_profile_sensor_data)
        if not local:
            node.create_subscription(NavPath, "/plan", plan_received, qos_profile_sensor_data)
            node.create_subscription(Twist, CMD, velocity_received, 1)
        if not local:
            ndt_input = node.create_publisher(PointCloud2, NDT_CLOUD, qos_profile_sensor_data)
            node.create_timer(0.02, deliver_scan)
        node.create_subscription(PointCloud2, CLOUD, receive_scan, qos_profile_sensor_data)
        node.create_subscription(PoseWithCovarianceStamped, POSE, lambda m: record("定位", m), qos_profile_sensor_data)
        if not local:
            node.create_subscription(Odometry, args.odom, lambda m: record("里程计", m), qos_profile_sensor_data)
        if not local:
            import yaml
            from geometry_msgs.msg import TransformStamped
            from tf2_ros import StaticTransformBroadcaster
            frames = yaml.safe_load(tf.all_frames_as_yaml()) or {}
            if course:
                if "base_link" in frames or "odom" in frames or node.count_publishers(args.odom):
                    raise RuntimeError("课程 A 要求 base_link、odom 无已有父坐标系且专用里程计空闲")
                from leg_odometry import LegOdometry
                velocity = node.create_publisher(Odometry, args.odom, 10)

                def emit_velocity(msg, _tf):
                    # Preserve the leg origin. Nav2 consumes twist in base_link only.
                    msg.header.frame_id = velocity_frame
                    velocity.publish(msg)

                adapter = LegOdometry(node, tf, emit=emit_velocity)
                print("课程 A · NDT 直接发布 map → base_link，腿部里程计只提供速度", flush=True)
            elif args.odom == "/odom" and not node.count_publishers("/odom"):
                if "base_link" in frames or tf.can_transform("odom", "base_link", Time()):
                    raise RuntimeError("base_link 已有父坐标系，不能重复发布 TF。请检查已有里程计")
                from leg_odometry import LegOdometry
                adapter = LegOdometry(node, tf)
                print("使用真机 /aima/mc/leg_odometry 和胸前 IMU 外参生成 /odom 与动态 TF", flush=True)
            # The rectifier rotates point coordinates by -90 degrees about X.
            # Its output frame therefore has +90 degrees relative to the raw lidar.
            corrected = TransformStamped()
            corrected.header.stamp = node.get_clock().now().to_msg()
            corrected.header.frame_id = "lidar_chest_front"
            corrected.child_frame_id = lidar
            corrected.transform.rotation.x = corrected.transform.rotation.w = math.sqrt(0.5)
            static_tf = StaticTransformBroadcaster(node)
            if course:
                identity = TransformStamped()
                identity.header.stamp = corrected.header.stamp
                identity.header.frame_id = "map"
                identity.child_frame_id = "odom"
                identity.transform.rotation.w = 1.0
                static_tf.sendTransform([corrected, identity])
            else:
                static_tf.sendTransform(corrected)
        if course:
            grid_pub = publish_course_grid(node, grid)
        start("雷达校正", sys.executable, "-u", RECTIFIERS / "pcl_rectifier.py",
              "--ros-args", "-p", f"output_frame:={lidar}")
        while not wait(lambda: not missing(), 18):
            print("继续等待传感器和 TF，缺少或过期 " + "、".join(missing()), flush=True)
        pcd = directory / "map_merged.pcd"
        pkg = Path(get_package_share_directory("lidar_localization_ros2"))
        params = {"map_path": str(pcd), "set_initial_pose": "false", "initial_pose_qw": "1.0",
                  "base_frame_id": lidar if local else "base_link", "enable_debug": "false",
                  "enable_map_odom_tf": str(prior).lower(), "use_odom_tf_prior": str(prior).lower(),
                  "odom_hold_seconds": "0.0", "ndt_resolution": "0.35", "voxel_leaf_size": "0.10",
                  "score_threshold": "0.16", "scan_max_range": "30.0"}
        if course:
            params.update(use_odom="false", use_imu="false")
        node.create_subscription(PoseWithCovarianceStamped, "/initialpose", manual_pose, 5)
        seed = saved_start(directory, lookup)
        if seed:
            x, y, yaw, radius = seed
            params.update(set_initial_pose="true", initial_pose_x=float(x), initial_pose_y=float(y),
                          initial_pose_qz=math.sin(yaw / 2), initial_pose_qw=math.cos(yaw / 2))
            print(f"起始区中心 ({x:.2f}, {y:.2f})，朝向 {math.degrees(yaw):.1f}°，半径 {radius:.2f} m", flush=True)
        start("NDT", "ros2", "run", "lidar_localization_ros2", "lidar_localization_node",
              "--ros-args", "--log-level", "warn", "-r", "__node:=lidar_localization", "-r", f"/cloud:={CLOUD if local else NDT_CLOUD}",
              "-r", "/map:=/x2_real/ndt_input", "--params-file", pkg / "param/localization.yaml",
              *[v for k, value in params.items() for v in ("-p", f"{k}:={value}")])
        start("NDT 生命周期", "ros2", "run", "nav2_lifecycle_manager", "lifecycle_manager",
              "--ros-args", "-r", "__node:=x2_ndt_manager", "-p", "autostart:=true",
              "-p", "bond_timeout:=0.0", "-p", "node_names:=[lidar_localization]")
        if grid.is_file():
            if not course:
                start("二维地图", "ros2", "run", "nav2_map_server", "map_server",
                      "--ros-args", "-r", "__node:=x2_grid_server",
                      "-p", f"yaml_filename:={grid}", "-p", "topic_name:=/x2_real/grid")
                start("地图生命周期", "ros2", "run", "nav2_lifecycle_manager", "lifecycle_manager",
                      "--ros-args", "-r", "__node:=x2_grid_manager", "-p", "autostart:=true",
                      "-p", "bond_timeout:=0.0", "-p", "node_names:=[x2_grid_server]")
            rviz = HERE / "config/x2_grid.rviz"
            print(f"二维底图 {directory.name} → /x2_real/grid", flush=True)
        elif not args.headless:
            start("三维底图", "ros2", "run", "pcl_ros", "pcd_to_pointcloud", "--ros-args",
                  "-p", f"file_name:={pcd}", "-p", "tf_frame:=map", "-p", "publishing_period_ms:=2000",
                  "-r", "cloud_pcd:=/x2_real/saved_map")
            rviz = ROS_WORKSPACE / "src/sim_navigation/rviz/course_localization.rviz"
        if not args.headless:
            start("RViz", "rviz2", "-d", rviz, "--ros-args",
                  "-r", "/x2_sim/saved_map:=/x2_real/saved_map")
            if course:
                def check_display():
                    connected = any(ep.node_name in ("rviz", "rviz2") for ep in
                                    node.get_subscriptions_info_by_topic(grid_pub.topic_name))
                    if connected != check_display.last:
                        print("【RViz 已订阅底图】" if connected else
                              "【未发现 RViz 底图订阅】请勾选 Navigation grid，等待 DDS 连接。", flush=True)
                        check_display.last = connected
                check_display.last = None
                node.create_timer(5.0, check_display)
        prompt = "请在 RViz 用 2D Pose Estimate 指定实际位置和朝向。"
        if seed:
            print("正在用起始区自动定位。", flush=True)
            matched = wait(ready, 25)
            if seed and (not matched or math.dist(pose_xy, (x, y)) > radius
                         or lookup(*pose_xy) != "空闲"):
                manual_required = True
                print("自动定位超时或结果不在起始区空地内。" + prompt, flush=True)

        else:
            print(prompt, flush=True)
        while not ready():
            if not wait(ready, 20):
                print("尚未获得连续匹配和 TF。" + prompt, flush=True)
        tracking_started = True
        report_location()
        if local:
            print("仅定位，输出雷达位姿。未启动 Nav2。", flush=True)
            wait(lambda: False)
        start("Nav2", "ros2", "launch", HERE / "config/x2_navigation.launch.py",
              f"grid:={grid}", f"odometry:={args.odom}", f"preview_only:={str(course).lower()}")
        while not wait(navigation_active, 30):
            print("Nav2 仍在启动。" + (prompt if not ready() else "等待导航服务就绪。"), flush=True)
        nav_active = True
        if args.walk:
            from walk_bridge import WalkBridge
            walk = WalkBridge(node, CMD)
            walk.open()
        stable_since = None
        next_notice = 0.0

        def monitor():
            nonlocal nav_ready, stable_since, next_notice
            now = monotonic()
            valid = ready()
            valid_for_preview = valid
            reasons = []
            if walk and valid:
                now_ns = node.get_clock().now().nanoseconds
                reasons = walk_delays(now_ns, now, last, seen)
                if not tf.can_transform("map", "base_link", Time()):
                    reasons.append("缺少 map → base_link")
                else:
                    transform = tf.lookup_transform("map", "base_link", Time())
                    pos = transform.transform.translation
                    age = (now_ns - Time.from_msg(transform.header.stamp).nanoseconds) / 1e9
                    if abs(age) >= WALK_MAX_AGE:
                        reasons.append(f"机身 TF 时间差 {age:.3f}s")
                    cell = lookup(pos.x, pos.y)
                    if cell != "空闲":
                        reasons.append(f"机身所在格为{cell}")
                valid = not reasons
            if not valid:
                if walk and nav_ready:
                    walk.stop()
                    print("行走暂停，已请求停车。", flush=True)
                if nav_ready or now >= next_notice:
                    detail = "；".join(reasons) if reasons else timeout_details()
                    print(("【可点目标仅预览】行走暂停。" if walk and valid_for_preview else "暂停接收目标，等待数据恢复。") + detail, flush=True)
                    next_notice = now + 5
                nav_ready = False
                stable_since = None
            elif stable_since is None:
                stable_since = now
            check_goal()
            if walk:
                reason = walk.tick(nav_ready and active_goal is not None and "plan" in reported)
                if reason:
                    walk.stop()
                    print(reason, flush=True)
                    nav_ready = False
                    stable_since = None
                    check_goal()
            if (not nav_ready and stable_since is not None and now - stable_since >= 1.0
                    and pending_goal is None and active_goal is None and target_server.server_is_ready()):
                nav_ready = True
                show_base_cell()
                print("【定位成功 · 导航就绪】可以点目标（2D Goal Pose）。" + ("行走测试，按住 W 许可，空格取消。" if walk else "【课程 A · 只预览路径】" if course else "【仅规划】行走需要 --walk。"), flush=True)
            return False

        wait(monitor)
    finally:
        nav_ready = False
        signal.signal(signal.SIGINT, signal.SIG_IGN)
        if walk:
            try:
                walk.close()
            except Exception as exc:
                print(f"控制源清理失败，请现场检查 {exc}", flush=True)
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
    parser = argparse.ArgumentParser(description="真机 NDT 和 Nav2，默认不接管运控")
    parser.add_argument("name", help="maps 下的地图目录名")
    parser.add_argument("--walk", action="store_true", help="有人值守的 AimDK 短距离行走测试，按住 W 许可")
    parser.add_argument("--localize", action="store_true", help="仅验证雷达定位，无需里程计和二维图")
    parser.add_argument("--course-a", action="store_true", help="课程 A 直接定位，仅规划")
    parser.add_argument("--odom", help="真机 Odometry 话题")
    parser.add_argument("--headless", action="store_true", help="由外部 RViz 发布 /initialpose")
    parser.add_argument("--check", action="store_true", help="只检查地图文件")
    args = parser.parse_args()
    if args.course_a and (args.walk or args.localize or args.odom is not None):
        parser.error("课程 A 仅用于定位和规划对照，不支持 --walk、--localize 或自定义 --odom")
    if args.odom is None:
        args.odom = "/x2_real/course_odom" if args.course_a else "/odom"
    if not re.fullmatch(r"[\w][\w.-]*", args.name) or not re.fullmatch(r"/[\w/]+", args.odom):
        parser.error("请提供地图目录名和绝对里程计话题")
    directory = MAPS / args.name
    validate(directory, args.localize)
    if args.check:
        print("地图文件检查通过", directory)
        print("起始区", saved_start(directory, grid_status(directory)) if (directory / "projected_map.yaml").exists() else None)
        return
    if args.walk and (args.localize or args.headless or not sys.stdin.isatty()):
        parser.error("--walk 需要交互式终端和完整图形导航")
    if not Path("/.dockerenv").exists():
        parser.error("请在 Docker 容器内运行")
    if not args.headless and not os.environ.get("DISPLAY"):
        parser.error("未设置 DISPLAY，请使用图形容器或 --headless")
    os.environ.setdefault("FASTRTPS_DEFAULT_PROFILES_FILE", str(HERE / "config/x2_receive.xml"))
    os.environ.update(ENVIRONMENT)
    if os.environ.get("X2_REAL_MAPPING_ENV_READY") != "1":
        load_mapping_environment(__file__)
    if args.walk and os.environ.get("X2_WALK_ENV") != "1":
        os.execvp("bash", ["bash", "-c", 'set -e; source /workspace/aimdk/install/local_setup.bash; export X2_WALK_ENV=1; exec "$@"',
                            "walk", sys.executable, "-u", str(HERE / "real_navigation.py"), *sys.argv[1:]])
    signal.signal(signal.SIGTERM, signal.default_int_handler)
    if args.walk:
        print("【真机行走模式】目标限 1 米，路径就绪后持续按 W 许可，空格取消。", flush=True)
    elif args.course_a:
        print("【课程 A · 仅规划】未接入运控，不会行走。", flush=True)
    elif not args.localize:
        print("【仅规划】当前只验证路径和速度。真机行走需启动时加 --walk。", flush=True)
    with TemporaryDirectory(prefix="x2-grid-") as scratch:
        run(args, directory, navigation_grid(directory, scratch))


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        print("已退出导航")
    except (RuntimeError, OSError) as exc:
        sys.exit(f"启动或运行失败：{exc}")
