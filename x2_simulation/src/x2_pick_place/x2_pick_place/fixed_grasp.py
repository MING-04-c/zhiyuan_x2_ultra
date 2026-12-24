#!/usr/bin/env python3
"""Execute a fixed-base, fixed-joint upper-body grasp sequence.

Optional right-arm alignment shifts the tested reach waypoints in torso coordinates.
"""

import argparse
import json
import math
import sys
import time
from pathlib import Path

import numpy as np
import rclpy
from scipy.optimize import least_squares
import yaml
from aimdk_msgs.msg import UpperBodyCommandArray
from rclpy.time import Time

from .table_pose import Feedback, Geometry, JOINTS, SD, SLICES, TOPIC, URS, SetMcAction, command


RATE_HZ = 50
ARM_NAMES = JOINTS[2:]


def load_plan(filename):
    data = yaml.safe_load(Path(filename).read_text(encoding="utf-8"))
    if not isinstance(data, dict) or not isinstance(data.get("phases"), list):
        raise ValueError("配置需要 phases 列表")
    phases = []
    for item in data["phases"]:
        if not isinstance(item, dict) or not item.get("name"):
            raise ValueError("每个阶段需要 name")
        duration = float(item.get("duration_s", 1.0))
        if not math.isfinite(duration) or duration <= 0:
            raise ValueError(f"阶段 {item['name']} 的 duration_s 必须大于 0")
        angles = item.get("arm_deg", {})
        if not isinstance(angles, dict):
            raise ValueError(f"阶段 {item['name']} 的 arm_deg 必须是映射")
        opening = item.get("gripper", {})
        if not isinstance(opening, dict):
            raise ValueError(f"阶段 {item['name']} 的 gripper 必须是映射")
        phases.append(dict(name=str(item["name"]), duration=duration,
                           angles={str(k): float(v) for k, v in angles.items()},
                           gripper={str(k): float(v) for k, v in opening.items()}))
    return phases


def prepare_reach(plan, offset_mm, align_only, geometry):
    """Translate the four absolute right-arm waypoints, preserving each orientation."""
    if [phase["name"] for phase in plan] != [
        "张开右爪", "预抓取", "前伸", "闭合右爪", "抬升", "回撤"
    ]:
        raise ValueError("对位和偏移参数适用于 right_reach.yaml")
    right = SLICES[1]
    delta = np.asarray(offset_mm, dtype=float) / 1000
    if not np.isfinite(delta).all():
        raise ValueError("偏移量需要三个有限数值")
    for i in (1, 2, 4, 5):
        phase = plan[i]
        if set(phase["angles"]) != set(JOINTS[right]):
            raise ValueError(f"{phase['name']} 需要完整的右臂七关节角度")
        q = resolve_phase(phase, np.zeros(len(JOINTS)), geometry)
        if delta.any():
            shift_right(phase, q, delta, geometry)
        pos, _ = geometry.pose(q, 1)
        print(f"{phase['name']} 右爪基座目标 [前,左,上] mm {np.round(pos * 1000, 1)}")
    if align_only:
        # Keep publishing the reach pose throughout the visual check.
        plan[3] = dict(name="张爪对位", duration=5., angles={}, gripper={"right": plan[0]["gripper"]["right"]})
        for phase in plan[4:]:
            phase["gripper"] = plan[3]["gripper"]
    return plan


def shift_right(phase, q, delta, geometry):
    right = SLICES[1]
    origin, rotation = geometry.pose(q, 1)
    seed = q[right].copy()

    def error(angles):
        q[right] = angles
        pos, rot = geometry.pose(q, 1)
        return np.r_[pos - origin - delta, .15 * (rot - rotation).ravel(),
                     .002 * (angles - seed)]

    result = least_squares(error, seed, bounds=geometry.limits[right].T)
    q[right] = result.x
    if not result.success or np.linalg.norm(result.fun[:12]) > .001:
        raise ValueError(f"{phase['name']} 无法保持姿态到达该偏移，请调整 --offset-mm")
    phase["angles"] = dict(zip(JOINTS[right], np.degrees(result.x)))


def switch_to_urs(node, feedback):
    deadline = time.monotonic() + 8
    last = "等待运控反馈"
    while time.monotonic() < deadline:
        rclpy.spin_once(node, timeout_sec=.05)
        try:
            mode, status, _, _ = feedback.read()
            if (mode, status) == (URS, 100):
                return
            last = f"{mode} {status}"
            if (mode, status) != (SD, 100):
                raise ValueError(f"需要 STAND_DEFAULT 100，当前 {last}")
            break
        except ValueError as exc:
            last = str(exc)
    else:
        raise ValueError(last)

    client = node.create_client(SetMcAction, "/aimdk_5Fmsgs/srv/SetMcAction")
    if not client.wait_for_service(timeout_sec=2):
        raise ValueError("运控模式服务不可用")
    request = SetMcAction.Request()
    request.header.stamp = node.get_clock().now().to_msg()
    request.source = "x2.fixed_grasp"
    request.command.action_desc = URS
    future = client.call_async(request)
    while time.monotonic() < deadline:
        rclpy.spin_once(node, timeout_sec=.05)
        if not future.done():
            continue
        if future.exception() or future.result().response.status.value != 1:
            raise ValueError("运控拒绝切换 URS")
        try:
            if feedback.read()[:2] == (URS, 100):
                return
        except ValueError:
            pass
    raise ValueError("切换 URS 超时")


def resolve_phase(phase, start, geometry):
    target = start.copy()
    for name, degrees in phase["angles"].items():
        if name not in ARM_NAMES:
            raise ValueError(f"未知关节 {name}")
        index = JOINTS.index(name)
        value = math.radians(degrees)
        if not geometry.limits[index, 0] <= value <= geometry.limits[index, 1]:
            raise ValueError(f"{name} 超出 URDF 限位")
        target[index] = value
    return target


def resolve_gripper(phase, opening):
    result = list(opening)
    for side, value in phase["gripper"].items():
        if side not in ("left", "right"):
            raise ValueError(f"未知夹爪 {side}")
        if not 0 <= value <= 1:
            raise ValueError(f"{side} 夹爪开度必须在 0 到 1")
        result[0 if side == "left" else 1] = value
    return result


def read_ready(node, feedback, *, require_urs=False):
    deadline = time.monotonic() + 8
    reason = "等待反馈"
    while time.monotonic() < deadline:
        rclpy.spin_once(node, timeout_sec=.02)
        try:
            mode, status, current, opening = feedback.read()
            if require_urs:
                if (mode, status) != (URS, 100):
                    raise ValueError(f"当前 {mode} {status}")
                # Start from MC's current targets to avoid a jump on takeover.
                current[2:] = feedback.drive()
            return mode, status, current, opening
        except ValueError as exc:
            reason = str(exc)
    raise ValueError(f"等待运控反馈超时 · {reason}")


def expand(plan, current, opening, geometry):
    targets = []
    for phase in plan:
        current = resolve_phase(phase, current, geometry)
        opening = resolve_gripper(phase, opening)
        targets.append((phase, current, opening))
    return targets


def stream(node, feedback, publisher, start, targets, geometry):
    deadline = time.monotonic() + 3
    while not publisher.get_subscription_count():
        if time.monotonic() >= deadline:
            raise ValueError("上肢指令没有匹配的订阅端")
        rclpy.spin_once(node, timeout_sec=.02)

    elbow = JOINTS.index("right_elbow_joint")
    # 调整轨迹时请保留零时间戳，最后一帧也一样。AimDK 使用控制器的接收时间。
    # 非零时间戳与接收时间相差超过 200 ms 时，控制器会丢弃指令。
    # 实机联调时 Docker 时钟比机器人慢约 3.3 s。使用零时间戳后，
    # 右爪实测达到 0.80 和 0.20，右肘也有响应。
    stamp = Time(nanoseconds=0).to_msg()
    sequence = 0
    period = 1 / RATE_HZ
    next_tick = time.monotonic()
    for number, (phase, target, grip) in enumerate(targets, 1):
        print(f"{number}. {phase['name']}  {phase['duration']:.2f}s", flush=True)
        begin = next_tick
        next_report = begin
        while rclpy.ok():
            time.sleep(max(0., next_tick - time.monotonic()))
            for _ in range(12):
                rclpy.spin_once(node, timeout_sec=0)
            mode, status, actual, opening = feedback.read()
            if (mode, status) != (URS, 100) or not publisher.get_subscription_count():
                raise ValueError(f"上肢控制连接或模式已变化 · {mode} {status}")
            now = time.monotonic()
            ratio = min(1., max(0., (now - begin) / phase["duration"]))
            smooth = ratio * ratio * (3. - 2. * ratio)
            desired = start + smooth * (target - start)
            msg = command(desired, grip, URS, sequence, stamp)
            msg.source = "x2.fixed_grasp"
            publisher.publish(msg)
            sequence += 1
            next_tick += period
            if next_tick <= now:
                next_tick = now + period
            if now >= next_report or ratio >= 1:
                print(f"  右肘目标 {math.degrees(desired[elbow]):.2f}° 实测 {math.degrees(actual[elbow]):.2f}°"
                      f"  右爪目标 {grip[1]:.2f} 实测 {opening[1]:.2f}"
                      f"  状态 {feedback.samples['hand'][1].right_hands[0].state}", flush=True)
                next_report = now + .5
            if ratio >= 1:
                position, _ = geometry.pose(actual, 1)
                print(f"  反馈关节角推算右爪基座 [前,左,上] mm {np.round(position * 1000, 1)}")
                break
        else:
            raise ValueError("ROS 已停止")
        start = target
    print(f"上肢指令发送结束，共 {sequence} 帧。动作响应见实测值。")


def execute(plan, execute, *, offset_mm=None, align_only=False, offline=False):
    geometry = Geometry()
    if offset_mm is not None or align_only or offline:
        plan = prepare_reach(plan, offset_mm if offset_mm is not None else [0, 0, 0],
                             align_only, geometry)
    if offline:
        for phase, _, grip in expand(plan, np.zeros(len(JOINTS)), [0., 0.], geometry):
            print(f"{phase['name']}  {phase['duration']:.1f}s  右爪 {grip[1]:.2f}")
        return
    rclpy.init(args=[])
    node = rclpy.create_node("x2_fixed_grasp")
    try:
        feedback = Feedback(node)
        mode, status, current, opening = read_ready(node, feedback)
        targets = expand(plan, current, opening, geometry)
        if execute:
            if node.count_publishers(TOPIC):
                raise ValueError("已有上肢指令发布者")
            switch_to_urs(node, feedback)
            publisher = node.create_publisher(UpperBodyCommandArray, TOPIC, feedback.qos)
            _, _, start, opening = read_ready(node, feedback, require_urs=True)
            stream(node, feedback, publisher, start, expand(plan, start, opening, geometry), geometry)
            return

        print(f"当前 {mode} {status}")
        report = []
        for number, (phase, target, grip) in enumerate(targets, 1):
            report.append({"name": phase["name"], "duration_s": phase["duration"],
                           "arm_deg": {n: math.degrees(target[i])
                                       for i, n in enumerate(ARM_NAMES, 2)},
                           "gripper": grip})
            print(f"{number}. {phase['name']}  {phase['duration']:.2f}s  gripper={grip}")
        print(json.dumps(report, ensure_ascii=False, indent=2))
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--config", required=True)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--execute", action="store_true", help="实际发布上肢指令")
    mode.add_argument("--offline", action="store_true", help="离线预览 right_reach 目标")
    parser.add_argument("--align-only", action="store_true", help="张爪对位 5 秒后张爪抬升回撤")
    parser.add_argument("--offset-mm", nargs=3, type=float, metavar=("X", "Y", "Z"),
                        help="右臂轨迹相对原配置偏移，躯干坐标系，前左上为正，毫米")
    args = parser.parse_args()
    try:
        execute(load_plan(args.config), args.execute, offset_mm=args.offset_mm,
                align_only=args.align_only, offline=args.offline)
    except (ValueError, OSError, KeyError) as exc:
        print(str(exc), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
