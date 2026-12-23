"""Plan the wrist observation path and optionally send it to the existing URS controller."""

import argparse
import json
import math
import sys
import time
from pathlib import Path

import numpy as np
import rclpy
from scipy.optimize import least_squares
from scipy.spatial.transform import Rotation

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from x2_pick_place.table_pose import (
    Feedback, Geometry, JOINTS, SD, SIDES, SLICES, TOPIC, URS, SetMcAction, UpperBodyCommandArray,
    command, initial_offset, stream_duration,
)
from wrist_mount import wrist_from_optical
from grasp_geometry import rigid
from observation_path import ObservationPath

RATE = 50
SPEED = 5
TOL = math.radians(1.0)


def camera_in_torso(geometry, q, side, wrist_camera):
    xyz, rotation, _ = geometry.chains[side][-1]
    wrist_from_base = np.eye(4)
    wrist_from_base[:3, 3], wrist_from_base[:3, :3] = xyz, rotation
    base_from_camera = np.linalg.solve(wrist_from_base, wrist_camera)
    origin, rot = geometry.pose(q, side)
    pose = np.eye(4)
    pose[:3, :3] = rot @ base_from_camera[:3, :3]
    pose[:3, 3] = rot @ base_from_camera[:3, 3] + origin
    return pose


def in_camera(geometry, q, side, wrist_camera, target):
    pose = camera_in_torso(geometry, q, side, wrist_camera)
    return pose[:3, :3].T @ (target - pose[:3, 3])


def plan(target, side, q, wrist_camera, *, geometry=None, bias=None, cloud=None, grip=(0., 0.)):
    geometry = geometry or Geometry()
    bias = np.zeros_like(q) if bias is None else bias
    segment = SLICES[side]
    lower, upper = geometry.limits[segment].T
    lower = np.maximum(lower, lower-bias[segment])
    upper = np.minimum(upper, upper-bias[segment])
    start = q[segment]
    margin = math.radians(.5)
    bounds = (np.minimum(lower+margin, np.maximum(start, lower)),
              np.maximum(upper-margin, np.minimum(start, upper)))
    current = q.copy()

    def residual(angles, standoff, rise):
        current[segment] = angles
        pose = camera_in_torso(geometry, current, side, wrist_camera)
        point = pose[:3, :3].T @ (target - pose[:3, 3])
        low = max(0., target[2] + rise - pose[2, 3])
        return np.r_[point - [0, 0, standoff], low, .004 * (angles - start)]

    checker = ObservationPath(q, side, cloud, wrist_camera, grip) if cloud is not None else None
    offsets = np.radians([
        [0, 0, 0, 0, 0, 0, 0],
        [-30, 0, 0, -25, 0, 15, 0],
        [-45, 15, 20, -45, 0, 15, 0],
        [-45, 20, -30, -45, -15, 30, 30],
    ])
    offsets[:, [1, 2, 4, 6]] *= 1 if side == 0 else -1
    candidates = (
        (.20, .060, 0), (.24, .100, 0), (.28, .140, 0), (.20, .020, 0),
        (.32, .175, 0), (.24, .100, 1), (.28, .140, 2), (.32, .160, 2),
        (.24, .080, 3), (.20, .060, 3),
    )
    reason = "当前关节限位内未求得瞄准该目标的观察位"
    endpoints = []
    for standoff, rise, seed in candidates:
        initial = np.clip(start + offsets[seed], *bounds)
        result = least_squares(
            residual, initial, bounds=bounds, args=(standoff, rise), max_nfev=85,
        )
        current[segment] = result.x
        point = in_camera(geometry, current, side, wrist_camera, target)
        if np.linalg.norm(point - [0, 0, standoff]) > .015:
            continue
        goal = current.copy()
        if checker is None:
            return path_result(q, [goal], side, point, 0)
        try:
            samples = checker.check(q, goal, side)
        except ValueError as exc:
            reason = str(exc)
            endpoints.append((goal, point))
        else:
            return path_result(q, [goal], side, point, samples)

    if endpoints:
        origin, _ = geometry.pose(q, side)
        camera_origin = camera_in_torso(geometry, q, side, wrist_camera)[:3, 3]

        def lift_residual(angles, shift, height):
            current[segment] = angles
            p, _ = geometry.pose(current, side)
            c = camera_in_torso(geometry, current, side, wrist_camera)[:3, 3]
            return np.r_[
                p-origin-shift, max(0., height-c[2]), .025*(c[:2]-camera_origin[:2]),
                .003*(angles-start),
            ]

        # Lift close to the robot before moving forward over the work surface.
        lateral = 1 if side == 0 else -1
        for retreat, up, outward in ((-.04, .20, .04), (-.10, .22, .06),
                                     (0., .32, .07), (-.08, .34, .10)):
            shift = [retreat, lateral*outward, up]
            height = max(camera_origin[2] + .11, target[2] + .045)
            result = least_squares(
                lift_residual, np.clip(start, *bounds), bounds=bounds,
                args=(shift, height), max_nfev=100,
            )
            current[segment] = result.x
            waypoint = current.copy()
            if np.linalg.norm(lift_residual(result.x, shift, height)[:4]) > .035:
                continue
            try:
                first = checker.check(q, waypoint, side)
            except ValueError as exc:
                reason = f"先抬再伸的起始段受阻 · {exc}"
                continue
            for goal, point in endpoints:
                try:
                    second = checker.check(waypoint, goal, side)
                except ValueError as exc:
                    reason = f"抬起后的观察段受阻 · {exc}"
                else:
                    return path_result(q, [waypoint, goal], side, point, first + second)
                midpoint = above_table_midpoint(geometry, side, wrist_camera, waypoint, goal, bounds)
                if midpoint is None:
                    continue
                try:
                    across = checker.check(waypoint, midpoint, side)
                    finish = checker.check(midpoint, goal, side)
                except ValueError as exc:
                    reason = f"绕行段受阻 · {exc}"
                    continue
                return path_result(q, [waypoint, midpoint, goal], side, point, first + across + finish)
    raise ValueError(reason)


def above_table_midpoint(geometry, side, wrist_camera, lift, goal, bounds):
    segment = SLICES[side]
    p0, _ = geometry.pose(lift, side)
    p1, _ = geometry.pose(goal, side)
    start = (lift + goal) / 2
    current = start.copy()
    xyz = (p0 + p1) / 2
    xyz[2] = max(p0[2], p1[2]) + .045
    camera_height = min(camera_in_torso(geometry, q, side, wrist_camera)[2, 3] for q in (lift, goal))

    def residual(angles):
        current[segment] = angles
        p, _ = geometry.pose(current, side)
        c = camera_in_torso(geometry, current, side, wrist_camera)[:3, 3]
        return np.r_[p-xyz, max(0., camera_height-c[2]), .023*(angles-start[segment])]

    result = least_squares(residual, start[segment], bounds=bounds, max_nfev=65)
    if np.linalg.norm(result.fun[:4]) > .03:
        return None
    current[segment] = result.x
    return current



def path_result(start, route, side, point, samples):
    segment = SLICES[side]
    durations = [stream_duration(a, b, SPEED) for a, b in zip([start, *route], route)]
    return dict(
        side=SIDES[side], expected_optical_m=point.tolist(),
        measured_arm_rad=start[segment].tolist(), observation_arm_rad=route[-1][segment].tolist(),
        route_arm_rad=[q[segment].tolist() for q in route], segment_duration_s=durations,
        path_samples=samples, duration_s=sum(durations),
    )


def prepare_urs(node):
    feedback = Feedback(node)
    deadline = time.monotonic() + 5
    reason = "等待运控反馈"
    while time.monotonic() < deadline:
        rclpy.spin_once(node, timeout_sec=.05)
        try:
            mode, status, _, _ = feedback.read()
        except ValueError as exc:
            reason = str(exc)
            continue
        break
    else:
        raise ValueError(reason)
    if node.count_publishers(TOPIC):
        raise ValueError("已有上肢指令发布者，无法开始观察")
    if (mode, status) == (URS, 100):
        return mode
    if (mode, status) != (SD, 100):
        raise ValueError(f"当前 {mode} 状态 {status}，自动切换需要稳定站立")
    client = node.create_client(SetMcAction, "/aimdk_5Fmsgs/srv/SetMcAction")
    if not client.wait_for_service(timeout_sec=2):
        raise ValueError("运控模式服务未就绪")
    for _ in range(16):
        rclpy.spin_once(node, timeout_sec=.002)
    if feedback.read()[:2] != (SD, 100) or node.count_publishers(TOPIC):
        raise ValueError("切换前运控状态已变化")
    req = SetMcAction.Request()
    req.header.stamp = node.get_clock().now().to_msg()
    req.source = "x2_wrist_observation"
    req.command.action_desc = URS
    future = client.call_async(req)
    deadline = time.monotonic() + 8
    while time.monotonic() < deadline:
        rclpy.spin_once(node, timeout_sec=.05)
        if not future.done():
            continue
        if future.exception() or future.result().response.status.value != 1:
            raise ValueError("运控拒绝切换 URS")
        try:
            mode, status, _, _ = feedback.read()
        except ValueError:
            continue
        if (mode, status) == (URS, 100):
            return mode
    raise ValueError(f"切换 URS 等待反馈超时，最后反馈 {mode} {status}")


def require_ready(node, feedback, stamp_ns):
    mode, status, q, grip = feedback.read()
    if (mode, status) != (URS, 100):
        raise ValueError(f"当前 {mode} 状态 {status}，进入稳定 URS 后重新取帧")
    if node.count_publishers(TOPIC):
        raise ValueError("上肢指令话题已有发布者")
    stamp = feedback.samples["arm"][1].header.stamp
    age = (stamp.sec*1_000_000_000 + stamp.nanosec - stamp_ns) / 1e9
    if not -.15 <= age <= 20:
        raise ValueError(f"双目快照已离开执行时间窗口（{age:.1f} 秒），请重新取帧")
    return q, grip


def stream(node, fb, geometry, start, route, durations, grip, bias, side, target, wrist_camera, expected):
    arrival_times = np.r_[0., np.cumsum(durations)]
    waypoints = [start, *route]
    duration, goal = arrival_times[-1], route[-1]
    pub = node.create_publisher(UpperBodyCommandArray, TOPIC, fb.qos)
    clock = time.monotonic
    deadline = clock() + 2
    begin = last = arrived = None
    seq = 0
    elapsed = 0.
    desired = start.copy()
    try:
        while rclpy.ok():
            tick = clock()
            for _ in range(12):
                rclpy.spin_once(node, timeout_sec=0)
            mode, status, q, opening = fb.read()
            if (mode, status) != (URS, 100) or np.max(np.abs(np.subtract(grip, opening))) > .05:
                raise ValueError("URS 状态或夹爪开度变化，已停止发送")
            if node.count_publishers(TOPIC) > 1:
                raise ValueError("检测到其他上肢指令来源，已停止发送")
            drive = fb.drive()
            if begin is None:
                if max(abs(q - start)) > TOL or max(abs(drive - (start + bias)[2:])) > TOL:
                    raise ValueError("规划起点已变化，请重新取帧")
                if pub.get_subscription_count():
                    begin = tick
                elif tick >= deadline:
                    raise ValueError("URS 没有接收观察位指令的订阅者")
            if begin is not None:
                if not pub.get_subscription_count() or (last is not None and tick-last > .12):
                    raise ValueError("运控连接中断或发送间隔超时")
                # Advance the reference only as the measured joints catch up.
                lag_deg = float(np.max(np.abs(np.degrees(desired - q))))
                rate = float(np.clip((3.0 - lag_deg) / 1.5, 0., 1.))
                if last is not None:
                    elapsed += (tick-last) * rate
                if tick - begin - elapsed > 6:
                    joint = int(np.argmax(np.abs(desired-q)))
                    raise ValueError(f"跟踪等待累计超过 6 秒 · {JOINTS[joint]} 偏差 {lag_deg:.1f}°")
                part = min(int(np.searchsorted(arrival_times[1:], elapsed, side="right")), len(route)-1)
                t = min(1., (elapsed-arrival_times[part])/durations[part])
                a, b = waypoints[part:part+2]
                desired = a + t*t*(3-2*t)*(b-a)
                error = np.degrees(desired - q)
                worst = int(np.argmax(np.abs(error)))
                if abs(error[worst]) > 4:
                    raise ValueError(
                        f"实测关节跟踪偏差超过 4°，已停止发送 · 第 {part + 1}/{len(route)} 段 {t:.0%} · "
                        f"{JOINTS[worst]} 目标 {math.degrees(desired[worst]):+.1f}°，"
                        f"实测 {math.degrees(q[worst]):+.1f}°，差 {error[worst]:+.1f}°"
                    )
                outgoing = desired + bias
                if np.any(outgoing[2:] < geometry.limits[2:, 0]) or np.any(
                    outgoing[2:] > geometry.limits[2:, 1]
                ):
                    raise ValueError("轨迹指令超出关节限位")
                stamp = fb.samples["arm"][1].header.stamp
                pub.publish(command(outgoing, grip, URS, seq, stamp))
                last, seq = tick, seq + 1
                if elapsed >= duration and np.max(np.abs(goal - q)) <= TOL:
                    arrived = tick if arrived is None else arrived
                    if tick - arrived >= .35:
                        optical = in_camera(geometry, q, side, wrist_camera, target)
                        if np.linalg.norm(optical - expected) > .035:
                            raise ValueError("接近关节目标，但实测关节换算的腕相机指向偏差过大")
                        return dict(status="arrived", sent=seq, final_optical_m=optical.tolist())
                else:
                    arrived = None
                if elapsed > duration + 2.0:
                    raise ValueError("观察位到位反馈超时")
            time.sleep(max(0, 1/RATE - (clock() - tick)))
        raise ValueError("观察动作已中止")
    finally:
        node.destroy_publisher(pub)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--execute", action="store_true")
    args = parser.parse_args()
    request = json.load(sys.stdin)
    target = np.asarray(request["target"], dtype=float)
    side = SIDES.index(request["side"])
    wrist_camera = rigid(request["wrist_camera"]) if "wrist_camera" in request else wrist_from_optical()
    cloud = np.asarray(request["scene_m"], dtype=float) if "scene_m" in request else None
    if target.shape != (3,) or not np.isfinite(target).all():
        raise ValueError("无效观察目标")
    if cloud is not None and (cloud.ndim != 2 or cloud.shape[1] != 3 or not np.isfinite(cloud).all()):
        raise ValueError("无效双目场景点")
    if args.execute and (cloud is None or not {"stamp_ns", "captured_wrist"} <= request.keys()):
        raise ValueError("执行观察位需要同帧的双目点云和腕关节 TF")
    captured_wrist = rigid(request["captured_wrist"]) if args.execute else None
    rclpy.init(args=[])
    node = rclpy.create_node("x2_wrist_observation")
    try:
        feedback = Feedback(node)
        geometry = Geometry()
        deadline = time.monotonic() + 5
        reason = "等待机器人反馈"
        while time.monotonic() < deadline:
            rclpy.spin_once(node, timeout_sec=.03)
            try:
                mode, status, q, grip = feedback.read()
                if args.execute:
                    q, grip = require_ready(node, feedback, request["stamp_ns"])
                    bias = initial_offset(feedback, q, mode, geometry)
                else:
                    bias = np.zeros_like(q)
            except ValueError as exc:
                reason = str(exc)
                continue
            break
        else:
            raise ValueError(reason)
        if args.execute:
            live_wrist = camera_in_torso(geometry, q, side, np.eye(4))
            shift = np.linalg.norm(live_wrist[:3, 3] - captured_wrist[:3, 3])
            rotation = Rotation.from_matrix(live_wrist[:3, :3].T @ captured_wrist[:3, :3])
            if shift > .012 or rotation.magnitude() > math.radians(3):
                raise ValueError("腕关节已离开双目采图时的姿态，请在 URS 中重新取帧")
        result = plan(target, side, q, wrist_camera, geometry=geometry, bias=bias, cloud=cloud, grip=grip)
        result["robot_mode"] = mode
        result["robot_status"] = status
        if args.execute:
            # Refresh after collision/IK computation before allowing the first command.
            for _ in range(24):
                rclpy.spin_once(node, timeout_sec=.004)
            now, actual_grip = require_ready(node, feedback, request["stamp_ns"])
            if max(abs(now-q)) > TOL or max(abs(feedback.drive() - (q+bias)[2:])) > TOL:
                raise ValueError("规划期间姿态或运控目标已改变，请重新取帧")
            if max(abs(np.subtract(grip, actual_grip))) > .05:
                raise ValueError("规划期间夹爪开度变化，请重新取帧")
            route = []
            for angles in result["route_arm_rad"]:
                waypoint = q.copy()
                waypoint[SLICES[side]] = angles
                route.append(waypoint)
            try:
                result.update(stream(
                    node, feedback, geometry, q, route, result["segment_duration_s"], grip,
                    bias, side, target, wrist_camera, result["expected_optical_m"],
                ))
            except ValueError as exc:
                raise ValueError(f"观察轨迹执行中止 · {exc}") from exc
        print(json.dumps(result))
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == "__main__":
    try:
        main()
    except (ValueError, RuntimeError, OSError) as exc:
        sys.exit(str(exc))
