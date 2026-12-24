"""Stage one for the blue snack bag. Run from /workspace with ROS and AimDK sourced."""
import argparse
import json
import sys
from pathlib import Path

import cv2
import numpy as np
import rclpy
from scipy.spatial import ConvexHull

PACKAGE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(PACKAGE))
from audit_snack_path import audit, hand_mesh, table
from stereo_capture import capture
from x2_pick_place.fixed_grasp import expand, read_ready, stream, TOPIC, UpperBodyCommandArray
from x2_pick_place.table_pose import Feedback, Geometry, JOINTS, SLICES, URS

LOG = PACKAGE.parents[1] / "log"
RIGHT = SLICES[1]


def locate(frame):
    with np.load(LOG / "snack_stereo_recheck.npz") as ref:
        if int(ref["rgb_ns"]) != 1798020983303288089:
            raise ValueError("蓝袋参考帧已改变")
        template = ref["bgr"][590:685, 710:790]
    image = frame["bgr"]
    match = cv2.matchTemplate(image, template, cv2.TM_CCOEFF_NORMED)
    _, score, _, (x, y) = cv2.minMaxLoc(match)
    u, v = x + 23, y + 88
    if score < .60 or abs(u - 733) > 25 or abs(v - 678) > 25:
        raise ValueError(f"蓝袋与原桌面场景匹配不足 {score:.3f}，像素 {u},{v}")
    depth = frame["depth_m"][v-4:v+5, u-4:u+5]
    valid = depth[np.isfinite(depth) & (depth > 0)]
    if len(valid) < 9:
        raise ValueError("袋边深度不足，请重新取帧")
    ray = np.linalg.solve(frame["K"], [u, v, 1])
    transform = frame["torso_from_camera"]
    target = transform[:3,:3] @ (ray * np.median(valid)) + transform[:3,3]
    print(f"蓝袋匹配 {score:.3f}，袋边像素 {u},{v}，躯干坐标 mm {np.round(target*1000,1)}")
    preview = image.copy()
    cv2.drawMarker(preview, (u, v), (0, 255, 255), cv2.MARKER_CROSS, 18, 2)
    if not cv2.imwrite(str(LOG / "snack_pregrasp.png"), preview):
        raise OSError("无法保存预览图")
    return target, u, v


def plan(frame, start, geometry):
    target, u, v = locate(frame)
    normal, offset, _ = table(frame, u, v)
    report = json.loads((LOG / "snack_path_audit.json").read_text())
    path = report["paths"][13]
    direction = np.array(path["approach"])
    vertices = np.vstack(list(hand_mesh(-.8).values()))
    mesh = vertices[ConvexHull(vertices).vertices]
    first = path["samples"][0]
    rows = audit(geometry, target, direction, path["roll_deg"], .14,
                 first["angles_deg"], mesh, normal, offset)
    pre = rows[0]
    if pre["tcp_error_mm"] > 2 or pre["angle_error_deg"] > 1 or pre["plane_gap_mm"] <= 0:
        raise ValueError(f"预抓取位求解失败 {pre}")
    print("预抓取中心 mm", np.round((target - .07*direction)*1000, 1))
    print("预抓取位夹爪离拟合桌面 mm", round(pre["plane_gap_mm"], 1))
    initial = np.degrees(start[RIGHT])
    final = np.array(pre["angles_deg"])
    if np.max(abs(initial - final)) < 2:
        raise ValueError("右臂已在预抓取位附近")
    # Transition for the observed elbow-bent start, outside the front edge.
    if np.max(abs(initial - [3, 1, -13, -111, -12, 20, 9])) > 10:
        raise ValueError(f"初始右臂姿势与本次桌沿过渡动作不匹配 {initial}")
    retract = initial.copy()
    retract[0] += 10
    retract[3] -= 10
    raised = retract.copy()
    raised[3] = -128
    raised[0] = 5
    phases = []
    previous = start.copy()
    for name, duration, angles in (
        ("张开右爪", 1.5, initial),
        ("向后收手", 2., retract),
        ("屈肘抬高", 2.5, raised),
        ("移动到袋前 70 mm", 4., final),
        ("张爪停留观察", 5., final),
    ):
        q = start.copy()
        q[RIGHT] = np.radians(angles)
        gaps = []
        for sample in np.linspace(previous, q, 51):
            p, r = geometry.pose(sample, 1)
            gaps.append(1000 * (p @ normal + np.min(mesh @ (r.T @ normal)) - offset))
        print(f"{name} {duration:.1f}s，桌面延伸平面最小间距 {min(gaps):.1f} mm")
        if name == "移动到袋前 70 mm" and min(gaps) <= 0:
            raise ValueError("横移经过桌面")
        phases.append(dict(name=name, duration=duration,
                           angles=dict(zip(JOINTS[RIGHT], angles)) if name != "张开右爪" else {},
                           gripper={"right": .8}))
        previous = q
    return phases


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--execute", action="store_true", help="实际张爪并移动到预抓取位")
    args = parser.parse_args()
    rclpy.init(args=[])
    node = rclpy.create_node("snack_pregrasp_preview")
    try:
        frame = capture(node)
        feedback = Feedback(node)
        mode, status, start, opening = read_ready(node, feedback)
        print("当前模式", mode, status)
        if mode == URS:
            start[2:] = feedback.drive()
        geometry = Geometry()
        phases = plan(frame, start, geometry)
        expand(phases, start, opening, geometry)
        if not args.execute:
            print("只读预览完成，标记图见", LOG / "snack_pregrasp.png")
            return
        if mode != URS or status != 100:
            raise ValueError("当前桌沿起姿需要 UPPERBODY_REMOTE_SPLIT 100")
        if node.count_publishers(TOPIC):
            raise ValueError("已有上肢指令发布者")
        publisher = node.create_publisher(UpperBodyCommandArray, TOPIC, feedback.qos)
        _, _, current, opening = read_ready(node, feedback, require_urs=True)
        if np.max(abs(current[RIGHT] - start[RIGHT])) > np.radians(1):
            raise ValueError("计算期间右臂起点变化，请重新取帧")
        targets = expand(phases, current, opening, geometry)
        stream(node, feedback, publisher, current, targets, geometry)
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError, KeyError) as exc:
        sys.exit(str(exc))
