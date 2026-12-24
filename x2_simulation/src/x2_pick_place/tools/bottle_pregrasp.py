"""Plan a right-hand pre-grasp at the middle of the foreground bottle."""

import argparse
import sys
from pathlib import Path

import cv2
import numpy as np
import rclpy
from scipy.optimize import least_squares
from scipy.spatial import ConvexHull

PACKAGE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(PACKAGE))
from audit_snack_path import audit, hand_mesh
from stereo_capture import capture
from x2_pick_place.fixed_grasp import (
    TOPIC,
    UpperBodyCommandArray,
    expand,
    read_ready,
    stream,
)
from x2_pick_place.table_pose import Feedback, Geometry, JOINTS, SLICES, URS

LOG = PACKAGE.parents[1] / "log"
RIGHT = SLICES[1]
REFERENCE_FRAME_NS = 1798027473182534505
REFERENCE_PIXEL = (676, 592)
REFERENCE_CROP = (654, 550, 702, 610)
REFERENCE_DIAMETER_PX = 35
TOOL_REACH_M = 0.135
PREGRASP_GAP_M = 0.07


def locate_bottle(frame):
    with np.load(LOG / "bottle_observation.npz") as reference:
        if int(reference["rgb_ns"]) != REFERENCE_FRAME_NS:
            raise ValueError("瓶子参考帧已改变，请重新保存当前瓶子画面")
        x0, y0, x1, y1 = REFERENCE_CROP
        template = reference["bgr"][y0:y1, x0:x1]

    image = frame["bgr"]
    search_x0, search_y0 = REFERENCE_PIXEL[0] - 100, REFERENCE_PIXEL[1] - 90
    search_x1, search_y1 = REFERENCE_PIXEL[0] + 100, REFERENCE_PIXEL[1] + 90
    search = image[search_y0:search_y1, search_x0:search_x1]
    response = cv2.matchTemplate(search, template, cv2.TM_CCOEFF_NORMED)
    _, score, _, (x, y) = cv2.minMaxLoc(response)
    u = search_x0 + x + REFERENCE_PIXEL[0] - x0
    v = search_y0 + y + REFERENCE_PIXEL[1] - y0
    if score < 0.55:
        raise ValueError(f"蓝标瓶身匹配不足 {score:.3f}，请重新取帧")

    depth = frame["depth_m"][v - 5:v + 6, u - 5:u + 6]
    valid = depth[np.isfinite(depth) & (depth > 0)]
    if len(valid) < 20:
        raise ValueError("瓶身中部有效双目深度不足")
    surface_depth = float(np.median(valid))
    ray = np.linalg.solve(frame["K"], [u, v, 1.0])
    transform = frame["torso_from_camera"]
    surface = transform[:3, :3] @ (ray * surface_depth) + transform[:3, 3]

    print(f"蓝标瓶身匹配 {score:.3f}，中部像素 {u},{v}")
    print("瓶身前表面躯干坐标 mm", np.round(surface * 1000, 1))
    # Cap centre relative to the label in the reference crop.
    cap_u, cap_v = u + 6, v - 51
    patch = frame["depth_m"][cap_v-3:cap_v+4, cap_u-4:cap_u+5]
    depths = patch[np.isfinite(patch) & (patch > 0)]
    if not len(depths):
        raise ValueError("瓶盖深度缺失")
    cap_ray = np.linalg.solve(frame["K"], [cap_u, cap_v, 1.0])
    cap = transform[:3, :3] @ (cap_ray * np.median(depths)) + transform[:3, 3]
    return surface, surface_depth, cap


def fit_table(frame):
    depth = frame["depth_m"]
    height, width = depth.shape
    y, x = np.indices((height, width))
    region = ((x >= 567) & (x <= 645) & (y >= 555) & (y <= 690))
    valid = region & np.isfinite(depth) & (depth > 0.2) & (depth < 1.0)
    pixels = np.column_stack((x[valid], y[valid], np.ones(valid.sum())))
    camera_points = (pixels @ np.linalg.inv(frame["K"]).T) * depth[valid, None]
    transform = frame["torso_from_camera"]
    points = camera_points @ transform[:3, :3].T + transform[:3, 3]
    if len(points) < 500:
        raise ValueError("瓶子旁桌面深度点不足，无法拟合桌面")

    design = np.column_stack((points[:, :2], np.ones(len(points))))
    coefficients = least_squares(
        lambda values: design @ values - points[:, 2],
        [0.0, 0.0, 0.15],
        loss="soft_l1",
        f_scale=0.005,
    ).x
    normal = np.r_[-coefficients[:2], 1.0]
    scale = np.linalg.norm(normal)
    normal /= scale
    offset = coefficients[2] / scale
    residual = np.abs(points @ normal - offset)
    print("桌面拟合残差 p50/p90 mm", np.round(np.percentile(residual, [50, 90]) * 1000, 1))
    return normal, offset


def plan(frame, start, measured, geometry, grasp=False):
    surface, surface_depth, cap = locate_bottle(frame)
    normal, offset = fit_table(frame)
    # Correct the visible wall along the camera view, independently of arm pose.
    view = surface - frame["torso_from_camera"][:3, 3]
    view -= normal * (view @ normal)
    view /= np.linalg.norm(view)
    radius = REFERENCE_DIAMETER_PX * surface_depth / (2 * frame["K"][0, 0])
    target = surface + radius * view
    height = cap @ normal - offset
    if not 0 < surface @ normal - offset < height:
        raise ValueError("瓶盖、标签和桌面高度不一致")
    target += normal * (offset + height / 2 - target @ normal)
    print("瓶心离桌面 mm", round((target @ normal - offset) * 1000, 1))
    print("瓶身直径估计 mm", round(radius * 2000, 1))
    print("夹爪闭合中心 mm", np.round(target * 1000, 1))
    vertices = np.vstack(list(hand_mesh(-0.8).values()))
    mesh = vertices[ConvexHull(vertices).vertices]
    seed = np.degrees(start[RIGHT])
    # Try forward and inward side grasps. Local Y closes across the bottle.
    candidates = []
    forward = np.cross([0., 1., 0.], normal)
    forward /= np.linalg.norm(forward)
    left = np.cross(normal, forward)
    tilt = np.radians(15)
    for yaw in (0, 10, 15, 20, 25, 30):
        angle = np.radians(yaw)
        across = np.cos(angle) * forward + np.sin(angle) * left
        direction = np.cos(tilt) * across - np.sin(tilt) * normal
        # audit measures roll from torso Z projected onto the tool cross-section.
        roll = np.degrees(np.arctan2(normal @ np.cross(direction, [0, 0, 1]),
                                     normal[2] - direction[2] * (normal @ direction)))
        rows = audit(geometry, target, direction, roll, TOOL_REACH_M, seed, mesh, normal, offset)
        error = max(row["tcp_error_mm"] for row in rows)
        rotation_error = max(row["angle_error_deg"] for row in rows)
        gap = min(row["plane_gap_mm"] for row in rows)
        print(f"向左偏 {yaw}°，全段最大误差 {error:.2f} mm / {rotation_error:.2f}°，桌面间距 {gap:.1f} mm")
        if error <= 3 and rotation_error <= 1.5 and gap > 0:
            travel = np.linalg.norm(np.array(rows[0]["angles_deg"]) - seed)
            candidates.append((travel, yaw, direction, rows))
    if not candidates:
        raise ValueError("瓶身侧抓全程未找到可行解")
    _, yaw, direction, rows = min(candidates, key=lambda item: item[0])
    pregrasp = rows[0]
    stop = target - direction * PREGRASP_GAP_M
    lift = start.copy()
    lift[RIGHT] = np.radians(rows[-1]["angles_deg"])
    try:
        for _ in range(10):
            lift = geometry.translate(lift, 1, normal * .003, np.zeros_like(lift))
    except ValueError as exc:
        print(f"模拟抬升未通过 · {exc}")
    else:
        print("瓶心沿桌面法向抬升 30 mm 逆解通过")
    print(f"右手朝前向左偏 {yaw}°，预抓取工具点 mm", np.round(stop * 1000, 1))
    print("工具点距瓶壁估计 mm", round((PREGRASP_GAP_M * np.cos(tilt) - radius) * 1000, 1))
    camera = np.linalg.inv(frame["torso_from_camera"])

    def project(point):
        pixel = frame["K"] @ (camera[:3, :3] @ point + camera[:3, 3])
        return tuple(np.rint(pixel[:2] / pixel[2]).astype(int))

    preview = frame["bgr"].copy()
    cv2.line(preview, project(stop), project(target), (255, 255, 255), 1)
    cv2.drawMarker(preview, project(target), (0, 255, 255), cv2.MARKER_CROSS, 16, 2)
    cv2.circle(preview, project(stop), 6, (0, 255, 0), 2)
    if not cv2.imwrite(str(LOG / "bottle_pregrasp.png"), preview):
        raise OSError("无法保存预览")

    final = np.array(pregrasp["angles_deg"])
    position, rotation = geometry.pose(measured, 1)
    measured_tcp = position + TOOL_REACH_M * rotation[:, 2]
    position, rotation = geometry.pose(start, 1)
    commanded_tcp = position + TOOL_REACH_M * rotation[:, 2]
    print("起点工具点指令与实测关节推算位置相差 mm",
          round(np.linalg.norm(commanded_tcp - measured_tcp) * 1000, 1))
    print("从实测位置到预抓取点，向前、向左、向上 mm",
          np.round(np.array([forward, left, normal]) @ (stop - measured_tcp) * 1000, 1))
    phases = []
    previous = start.copy()
    for name, duration, angles in (
        ("张开右爪", 1.5, seed),
        ("移到瓶心沿接近方向后退 70 mm 处", 4.0, final),
        ("张爪停留观察", 5.0, final),
    ):
        current = start.copy()
        current[RIGHT] = np.radians(angles)
        gaps = []
        for sample in np.linspace(previous, current, 51):
            position, rotation = geometry.pose(sample, 1)
            gaps.append(1000 * (
                position @ normal + np.min(mesh @ (rotation.T @ normal)) - offset
            ))
        print(f"{name} {duration:.1f}s，桌面延伸平面最小间距 {min(gaps):.1f} mm")
        if min(gaps) <= 0:
            raise ValueError("到瓶身预抓取位的过渡经过桌面")
        phases.append({
            "name": name,
            "duration": duration,
            "angles": dict(zip(JOINTS[RIGHT], angles)) if name != "张开右爪" else {},
            "gripper": {"right": 0.8},
        })
        previous = current
    if grasp:
        phases.pop()
        phases[-1]["align"] = True
        for row in rows[1:]:
            phases.append({
                "name": f"向瓶心接近，剩余 {row['remaining_mm']} mm",
                "duration": .32,
                "angles": dict(zip(JOINTS[RIGHT], row["angles_deg"])),
                "gripper": {"right": .8},
                "align": row is rows[-1],
            })
        for opening in (.7, .6, .5, .4):
            phases.append(dict(name="逐步夹合", duration=.45, angles={},
                               gripper={"right": opening}))
        print("直接夹取 · 14 段前伸共 70 mm，右爪开度逐步降至 0.40，原位保持")
    return phases


def tracked_targets(targets, feedback, geometry):
    # stream consumes one target at a time. Read feedback after each settling hold.
    correction = np.zeros(7)
    low, high = geometry.limits[RIGHT].T
    for phase, goal, grip in targets:
        command = goal.copy()
        command[RIGHT] += correction
        if not np.all((low <= command[RIGHT]) & (command[RIGHT] <= high)):
            raise ValueError("跟踪补偿超出右臂关节范围")
        yield phase, command, grip
        if not phase.get("align"):
            continue
        position, rotation = geometry.pose(goal, 1)
        tcp = position + TOOL_REACH_M * rotation[:, 2]
        for attempt in range(9):
            yield dict(name="等待读数稳定", duration=.55), command, grip
            _, _, actual, opening = feedback.read()
            p, r = geometry.pose(actual, 1)
            error = np.linalg.norm(p + TOOL_REACH_M * r[:, 2] - tcp)
            print(f"右爪工具点跟踪误差 {error*1000:.1f} mm")
            if not np.isfinite(error) or opening[1] < .75:
                raise ValueError("右爪位置无效或未充分张开")
            if error <= .006 and np.max(abs(actual[RIGHT] - goal[RIGHT])) < np.radians(2):
                break
            if attempt == 8:
                raise ValueError("实测位置未收敛，停止接近并保留张爪")
            step = np.clip(.65 * (goal[RIGHT] - actual[RIGHT]), -np.radians(1), np.radians(1))
            command = command.copy()
            command[RIGHT] = np.clip(command[RIGHT] + step, low, high)
            correction = command[RIGHT] - goal[RIGHT]
            yield dict(name="实测关节微调", duration=.4), command, grip
    yield dict(name="原位保持夹合", duration=2.), command, grip
    print(f"右爪最终实测开度 {feedback.read()[3][1]:.3f}，请观察瓶身夹持情况")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--grasp", action="store_true", help="继续对位并夹合，配合 --execute 运行实机")
    parser.add_argument("--execute", action="store_true", help="张开右爪并移到瓶前预抓取位")
    args = parser.parse_args()
    rclpy.init(args=[])
    node = rclpy.create_node("bottle_pregrasp_preview")
    try:
        frame = capture(node)
        feedback = Feedback(node)
        mode, status, measured, opening = read_ready(node, feedback)
        start = measured.copy()
        print("当前模式", mode, status)
        if mode == URS:
            start[2:] = feedback.drive()
        geometry = Geometry()
        phases = plan(frame, start, measured, geometry, args.grasp)
        expand(phases, start, opening, geometry)
        if not args.execute:
            print("只读预览完成，标记图见", LOG / "bottle_pregrasp.png")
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
        if args.grasp:
            targets = tracked_targets(targets, feedback, geometry)
        stream(node, feedback, publisher, current, targets, geometry)
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError, KeyError) as exc:
        sys.exit(str(exc))
