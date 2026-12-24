"""Point selection to same-side wrist localization, without closing the gripper."""
import base64
import time
from collections import deque

import cv2
import numpy as np

from grasp_geometry import camera, rigid, scene_points
from refine_target import associate
from wrist_mount import wrist_from_optical


def decode_metric(item, image, clock):
    if not item.get("global_time") or not 0 <= item["skew_ms"] <= 15:
        raise ValueError("腕部 RGB-D 时间域或帧差异常")
    if clock is None or time.monotonic() - clock[0] > 12:
        raise ValueError("等待 PC2 时钟往返测量")
    packed = cv2.imdecode(np.frombuffer(base64.b64decode(item["xyz_png"], validate=True),
                                       np.uint8), cv2.IMREAD_UNCHANGED)
    if packed is None or packed.dtype != np.uint16 or packed.shape != image.shape:
        raise ValueError("腕部 XYZ 与彩色图像不匹配")
    xyz = (packed.astype(np.float32) - 32768) * .001
    xyz[packed[:, :, 2] <= 32768] = np.nan
    if np.isfinite(xyz[:, :, 2]).sum() < 50:
        raise ValueError("腕部深度图中没有有效距离值")
    metadata = {key: item[key] for key in ("k", "coeffs", "model", "depth_scale", "captured_ns") if key in item}
    return dict(metadata, image=image, xyz=xyz, stamp_ns=int(item["captured_ns"] + clock[1]),
                clock_error_ns=clock[2], serial=item["serial"], skew_ms=item["skew_ms"])


def transform(t, p):
    return t[:3, :3] @ p + t[:3, 3]


def surface_grasp_candidate(point, intrinsic, torso_from_camera):
    """Build a camera-facing surface-contact candidate and image-horizontal pinch axis."""
    point = np.asarray(point, dtype=float)
    if point.shape != (3,) or not np.isfinite(point).all() or point[2] <= 0:
        raise ValueError("腕部抓取候选点无效")
    approach = point / np.linalg.norm(point)
    horizontal_ray = np.array([point[2] / intrinsic[0, 0], 0., 0.])
    closing = horizontal_ray - approach * (horizontal_ray @ approach)
    length = np.linalg.norm(closing)
    if length < 1e-8:
        raise ValueError("腕图无法确定夹合方向")
    closing /= length
    camera_from_torso = rigid(torso_from_camera)
    torso_point = transform(camera_from_torso, point)
    torso_approach = camera_from_torso[:3, :3] @ approach
    torso_closing = camera_from_torso[:3, :3] @ closing
    return {
        "frame": "torso_link",
        "contact_surface_m": torso_point.tolist(),
        "approach_m": torso_approach.tolist(),
        "closing_axis": torso_closing.tolist(),
        "source": "wrist_instance_depth",
    }


def world_pose(frame):
    if "odom_from_torso" not in frame or not str(frame.get("odom_frame", "")):
        raise ValueError("双目快照缺少同帧腿部里程计")
    return rigid(frame["odom_from_torso"])


def robot_clock(node, executor, stop):
    from aimdk_msgs.srv import GetMcAction
    from rclpy.time import Time

    client = node.create_client(GetMcAction, "/aimdk_5Fmsgs/srv/GetMcAction")
    if not client.wait_for_service(timeout_sec=2):
        raise ValueError("缺少机器人时钟测量服务 GetMcAction")
    for _ in range(5):
        stop()
        req = GetMcAction.Request()
        sent = time.time_ns()
        begin = time.monotonic_ns()
        req.request.header.stamp = node.get_clock().now().to_msg()
        future = client.call_async(req)
        executor.spin_until_future_complete(future, timeout_sec=.25)
        elapsed = time.monotonic_ns()-begin
        if future.done() and elapsed <= 40_000_000 and future.result().header.code == 0:
            remote = Time.from_msg(future.result().header.stamp).nanoseconds
            robot_offset = remote - sent - elapsed//2
            return robot_offset, elapsed//2
    raise ValueError("机器人时钟往返测量超时")


def wrist_sample(get_frame, side, odom_frame, stop):
    """Collect TF across a fresh exposure and use odometry near the same timestamp."""
    deadline = time.monotonic() + 8
    token = None
    while time.monotonic() < deadline:
        stop()
        frame = get_frame(side)
        if frame and "xyz" in frame:
            break
        if frame and "refresh" in frame:
            if token is None:
                token = str(time.monotonic_ns())
                frame["refresh"](frame["serial"], token)
            elif frame["generation"] == token:
                return frame, None, None, "rgb"
        time.sleep(.025)
    else:
        raise ValueError("所选腕相机未返回本次请求的新图，检查该侧 RGB 画面")
    import rclpy
    from grasp_capture import matrix, odom_pose
    from nav_msgs.msg import Odometry
    from rclpy.context import Context
    from rclpy.qos import qos_profile_sensor_data
    from rclpy.signals import SignalHandlerOptions
    from rclpy.time import Time
    from tf2_ros import Buffer, TransformException, TransformListener

    ctx = Context()
    rclpy.init(args=[], context=ctx, signal_handler_options=SignalHandlerOptions.NO)
    node = rclpy.create_node("x2_wrist_metric_tf", context=ctx)
    from rclpy.executors import SingleThreadedExecutor
    executor = SingleThreadedExecutor(context=ctx)
    executor.add_node(node)
    buffer = Buffer()
    listener = TransformListener(buffer, node)
    odom = deque(maxlen=160)
    node.create_subscription(Odometry, "/aima/mc/leg_odometry", odom.append, qos_profile_sensor_data)
    start = time.time_ns()
    deadline = time.monotonic() + 8
    reason = "所选腕未收到同步的彩色图与深度图，请查看相机诊断"
    try:
        robot_offset, clock_error = robot_clock(node, executor, stop)
        while time.monotonic() < deadline:
            stop()
            executor.spin_once(timeout_sec=.025)
            frame = get_frame(side)
            if frame and "error" in frame:
                raise ValueError(frame["error"])
            if not frame or not odom:
                continue
            stamp = frame["stamp_ns"]
            now = time.time_ns()
            if stamp - frame["clock_error_ns"] <= start or not 0 <= now - stamp < 700_000_000:
                reason = "等待新的腕部采集帧或检查 PC2 与 ROS 时间基准"
                continue
            stamp += robot_offset
            near = min(odom, key=lambda m: abs(Time.from_msg(m.header.stamp).nanoseconds-stamp))
            if near.header.frame_id != odom_frame or abs(Time.from_msg(near.header.stamp).nanoseconds-stamp) > 35_000_000:
                reason = "腕图与腿部里程计未同步"
                continue
            try:
                world = odom_pose(near, buffer)
                at = Time(nanoseconds=stamp)
                # D405 points are in color optical axes. Use the reviewed mount
                # when no explicitly optical TF is published.
                try:
                    cam = matrix(buffer, "torso_link", f"rgbd_wrist_{side}_color_optical_frame", at)
                    source = "color_optical_tf"
                except TransformException:
                    cam = matrix(buffer, "torso_link", f"{side}_wrist_roll_link", at) @ wrist_from_optical()
                    source = "mount_sketch_145mm_25deg"
                frame = dict(frame, stamp_ns=stamp, clock_error_ns=frame["clock_error_ns"] + clock_error)
                return frame, world, cam, source
            except TransformException as exc:
                reason = f"腕部采图时刻缺少 TF · {exc}"
        raise ValueError(reason)
    finally:
        executor.shutdown()
        node.destroy_node()
        ctx.try_shutdown()


def sequence(data, request, label, detect, snapshot, run, sample, stop, log, *, detect_head=None):
    side = request["side"]
    world = world_pose(data)
    frame_id = str(data["odom_frame"])
    previous = transform(world, request["target"])
    def stage(name):
        stop()
        log("阶段", name)

    stage("2 · 检查同侧腕相机能否取新图")
    sample(side, frame_id)
    stage("2 · 分轴对位并等待停稳")
    alignment = run("align_base.py", dict(request, odom_frame=frame_id,
                    odom_from_torso=world.tolist()), [])
    for report in alignment.get("segment_reports", ()):
        log("对位反馈", report)
    for field, quantity in (("requested_m", "要求位移"), ("base_measured_m", "实测位移")):
        if field in alignment:
            forward, left = np.asarray(alignment[field])*1000
            log("对位反馈", f"{quantity}（mm） 前向 {forward:+.1f}，左向 {left:+.1f}")
    stage("2 · 头部双目复拍")
    fresh = snapshot()
    if fresh["rgb_ns"] <= data["rgb_ns"] or str(fresh.get("odom_frame")) != frame_id:
        raise ValueError("复拍时间或里程计坐标系异常")
    world = world_pose(fresh)
    head = rigid(fresh["torso_from_camera"])
    predicted = transform(np.linalg.inv(world @ head), previous)
    items = detect_head(fresh) if detect_head else detect(fresh["bgr"])
    point, _, _ = associate(items, label, predicted, fresh["depth_m"], fresh["K"], .065)
    target = transform(head, point)
    wrist = fresh.get(f"torso_from_{side}_wrist")
    if wrist is None:
        raise ValueError("复拍帧缺少同侧腕关节外参")
    arm = dict(side=side, target=target.tolist(), stamp_ns=fresh["rgb_ns"],
               captured_wrist=wrist.tolist(), scene_m=scene_points(fresh).round(4).tolist())
    if f"torso_from_{side}_wrist_optical" in fresh:
        arm["wrist_camera"] = np.linalg.solve(wrist, fresh[f"torso_from_{side}_wrist_optical"]).tolist()
    stage("3 · 执行腕部观察位")
    result = run("plan_wrist_observation.py", arm, ["--execute"])
    if result.get("status") != "arrived":
        raise ValueError("关节反馈未确认到位")
    stage("4 · 到位后同侧腕复识别")
    frame, current, torso_from_camera, source = sample(side, frame_id)
    if source == "rgb":
        view = frame["image"].copy()
        if side == "right":
            view = cv2.rotate(view, cv2.ROTATE_180)
        matches = [(score, mask) for name, score, mask in detect(view)
                   if name.split(" · ")[0] == label.split(" · ")[0]]
        stop()
        for _, mask in matches:
            outlines = cv2.findContours(mask.astype(np.uint8), cv2.RETR_EXTERNAL,
                                        cv2.CHAIN_APPROX_SIMPLE)[0]
            cv2.drawContours(view, outlines, -1, (70, 220, 140), 2)
        message = ("腕图检出一个同类实例，请核对绿色轮廓是否为所选零食" if len(matches) == 1
                   else f"腕图检出 {len(matches)} 个同类实例，未能确认所选零食")
        result.update(status="wrist_rgb_review", wrist_message=message, alignment=alignment,
                      selected_label=label, wrist_side=side, serial=frame["serial"],
                      wrist_generation=frame["generation"], head_stamp_ns=fresh["rgb_ns"],
                      wrist_scores=[float(score) for score, _ in matches])
        return result, view
    expected = transform(np.linalg.solve(current, world), target)
    predicted = transform(np.linalg.inv(torso_from_camera), expected)
    image, xyz = frame["image"], frame["xyz"]
    if side == "right":
        # Rotate pixel grids together; XYZ values stay in the SDK optical frame.
        image = cv2.rotate(image, cv2.ROTATE_180)
        xyz = cv2.rotate(xyz, cv2.ROTATE_180)
    p, score, mask = associate(detect(image), label, predicted, xyz, None, .075)
    refined = transform(torso_from_camera, p)
    intrinsic = camera(frame["k"], image.shape[:2]).copy()
    if side == "right":
        intrinsic[0, 2] = image.shape[1] - 1 - intrinsic[0, 2]
        intrinsic[1, 2] = image.shape[0] - 1 - intrinsic[1, 2]
    candidate = surface_grasp_candidate(p, intrinsic, torso_from_camera)
    stop()
    result.update(status="localized", alignment=alignment, selected_label=label, wrist_side=side, serial=frame["serial"],
                  wrist_stamp_ns=frame["stamp_ns"], clock_error_ms=frame["clock_error_ns"]/1e6,
                  wrist_pair_skew_ms=frame["skew_ms"], wrist_transform_source=source,
                  wrist_score=float(score), wrist_xyz_m=p.tolist(), torso_xyz_m=refined.tolist(),
                  correction_m=(refined-expected).tolist(), head_stamp_ns=fresh["rgb_ns"],
                  grasp_candidate=candidate)
    view = image.copy()
    cv2.drawContours(view, cv2.findContours(mask.astype(np.uint8), cv2.RETR_EXTERNAL,
                     cv2.CHAIN_APPROX_SIMPLE)[0], -1, (70, 220, 140), 2)
    def project(point):
        uv = intrinsic @ point
        return tuple(np.rint(uv[:2] / uv[2]).astype(int))

    optical_approach = p / np.linalg.norm(p)
    optical_closing = np.asarray(candidate["closing_axis"])
    optical_closing = torso_from_camera[:3, :3].T @ optical_closing
    contact = project(p)
    cv2.drawMarker(view, contact, (0, 255, 255), cv2.MARKER_CROSS, 24, 2)
    cv2.arrowedLine(view, project(p - .04 * optical_approach), contact,
                    (0, 150, 255), 2, tipLength=.25)
    cv2.line(view, project(p - .035 * optical_closing), project(p + .035 * optical_closing),
             (255, 200, 40), 2)
    return result, view
