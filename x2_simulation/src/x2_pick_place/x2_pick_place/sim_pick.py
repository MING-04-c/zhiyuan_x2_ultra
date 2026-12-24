"""RGB-D box picking in the X2 retail scene, offline only."""

import argparse
import copy
import xml.etree.ElementTree as ET
from scipy.spatial.transform import Rotation
import json
import os
import time
from pathlib import Path

os.environ.setdefault("MUJOCO_GL", "egl")

import cv2
if __package__:
    from .wrist_mount import wrist_from_optical
else:
    from wrist_mount import wrist_from_optical

import mujoco as mj
import numpy as np
from scipy.optimize import least_squares


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--offset-mm", type=float, default=0, help="Lateral box shift on the tray"
    )
    parser.add_argument("--wrist-guided", action="store_true", help="Aim the simulated right wrist camera and reacquire the box before closing")
    parser.add_argument("--video", action="store_true")
    parser.add_argument("--viewer", action="store_true", help="打开售卖仓 MuJoCo 交互窗口")
    parser.add_argument("--from-head", action="store_true", help="从垂臂初始姿势用头部相机开始完整流程")
    parser.add_argument(
        "--straight-pick", action="store_true",
        help="Simulate base alignment and fixed-orientation Cartesian grasp segments",
    )
    parser.add_argument(
        "--front-offset-mm", type=float, default=0,
        help="Initial forward box offset on the tray in straight-pick mode",
    )
    parser.add_argument(
        "--closed-loop",
        action="store_true",
        help="Reobserve at pregrasp and verify the lift with RGB-D",
    )
    parser.add_argument(
        "--target-shift-mm",
        type=float,
        default=0,
        help="Simulate a lateral box shift at pregrasp in closed-loop mode",
    )
    parser.add_argument(
        "--target-shift-x-mm", type=float, default=0,
        help="Simulate a forward box shift before wrist refinement in straight-pick mode",
    )
    parser.add_argument("--out", type=Path, help="Directory for grasp evidence")
    parser.add_argument("--approach-shift-mm", type=float, default=0, help="Move box laterally after 30 mm of approach")
    parser.add_argument("--aimdk", action="store_true", help="Use isolated ROS 2 AIMDK loopback")
    args = parser.parse_args()
    if args.aimdk:
        args.from_head = True
    if args.approach_shift_mm and (not args.from_head or not abs(args.approach_shift_mm) <= 15):
        parser.error("Use --from-head and an approach shift within 15 mm")
    if args.from_head:
        args.straight_pick = True
        args.wrist_guided = True
        args.closed_loop = True
    if args.straight_pick:
        args.wrist_guided = True
    if args.wrist_guided:
        args.closed_loop = True
    if (args.front_offset_mm or args.target_shift_x_mm) and not args.straight_pick:
        parser.error("Forward offsets require --straight-pick")
    if not -60 <= args.front_offset_mm <= 60 or not -60 <= args.front_offset_mm + args.target_shift_x_mm <= 60:
        parser.error("The box must stay within ±60 mm of the fixture along X")
    if not -60 <= args.offset_mm <= 60:
        parser.error("Use an offset between -60 and 60 mm")
    if (
        not np.isfinite(args.target_shift_mm)
        or abs(args.offset_mm + args.target_shift_mm) > 60
    ):
        parser.error("The shifted box must stay within ±60 mm of the tray centre")
    if args.target_shift_mm and not args.closed_loop:
        parser.error("--target-shift-mm requires --closed-loop")
    root = next(
        path
        for path in Path(__file__).resolve().parents
        if (path / "sim_mujoco").is_dir()
    )
    scene = root / "sim_mujoco/configuration/robot/x2_urdf_v1.4/scene_test1.xml"
    name = f"{args.offset_mm:g}mm"
    if args.closed_loop:
        name = f"closed_loop/{name}_shift_{args.target_shift_mm:g}mm"
    if args.straight_pick:
        name = f"straight_pick/{name}_front_{args.front_offset_mm:g}mm_shift_{args.target_shift_x_mm:g}mm"
    elif args.wrist_guided:
        name = "wrist_guided/" + name
    if args.from_head:
        name = "head_first/" + name
        if args.approach_shift_mm:
            name += f"_approach_{args.approach_shift_mm:g}mm"
    out = args.out or root / "log/x2_pick_place" / name
    out.mkdir(parents=True, exist_ok=True)
    print(out)
    try:
        run(scene, out, args)
    except RuntimeError as exc:
        parser.exit(1, f"Grasp failed: {exc}\n")


def run(scene, out, args):
    model = build_model(scene, args.offset_mm, args.front_offset_mm, head_camera=args.from_head)
    data = mj.MjData(model)
    mj.mj_forward(model, data)
    renderer = mj.Renderer(model, height=480, width=640)
    viewer = None
    if args.viewer:
        import mujoco.viewer
        viewer = mujoco.viewer.launch_passive(model, data, show_left_ui=False, show_right_ui=False)
        with viewer.lock():
            viewer.cam.lookat[:] = [.22, -.14, .95]
            viewer.cam.distance = 1.55
            viewer.cam.azimuth = 120
            viewer.cam.elevation = -16
    options = mj.MjvOption()
    options.geomgroup[3:] = 0

    def render(camera):
        renderer.update_scene(data, camera=camera, scene_option=options)
        return renderer.render()

    def observe(camera="top"):
        rgb = render(camera)
        renderer.enable_depth_rendering()
        try:
            depth = render(camera)
        finally:
            renderer.disable_depth_rendering()
        return rgb, depth

    window = "X2 SIM | RGB-D"
    phase = "head search"
    last_display = 0.

    def cameras(stage, source=None, previous=None):
        nonlocal last_display
        rows, raw, estimates = [], {}, {}
        for key in ("head", "wrist"):
            camera = key + "_review"
            rgb, depth = observe(camera)
            raw[key + "_rgb"] = rgb.copy()
            raw[key + "_depth_m"] = depth
            cam = data.camera(camera)
            raw[key + "_xyz"] = cam.xpos.copy()
            raw[key + "_rotation"] = cam.xmat.reshape(3, 3).copy()
            raw[key + "_fovy"] = model.camera(camera).fovy.copy()
            try:
                point = wrist_box_center(model, data, rgb, depth, camera)
                estimates[key] = point
                label = "XYZ mm  " + "  ".join(f"{v:.1f}" for v in point * 1000)
            except RuntimeError:
                label = "No valid box depth"
            far = model.vis.map.zfar * model.stat.extent
            valid = np.isfinite(depth) & (depth > 0) & (depth < far * .999)
            raw[key + "_valid"] = valid
            # Log scale keeps nearby fingers and distant shelves distinguishable.
            scale = np.zeros_like(depth)
            scale[valid] = np.log(depth[valid] / .05) / np.log(10 / .05)
            heat = cv2.applyColorMap(np.uint8(np.clip((1-scale)*255, 0, 255)), cv2.COLORMAP_TURBO)
            heat[~valid] = 0
            beyond = valid & (depth > 10)
            heat[beyond] = (105, 105, 105)
            label += f"   {valid.mean():.0%} valid   {beyond.mean():.1%} >10m gray"
            row = cv2.resize(np.hstack([rgb[:, :, ::-1], heat]), (800, 300))
            bar = np.full((32, 800, 3), 28, np.uint8)
            role = "CONTROL" if key == source else "VIEW"
            cv2.putText(bar, f"{key.upper()}  {role}    {label}", (10,22), 0, .52, (150,255,185), 1, cv2.LINE_AA)
            rows.extend([bar, row])
        selected = estimates.get(source)
        title = f"SIM   {stage}    |    RGB     /     Depth log .05-10 m"
        if selected is not None and previous is not None:
            delta = (selected - previous)*1000
            title += "    dXYZ " + " ".join(f"{v:+.1f}" for v in delta) + " mm"
        banner = np.full((35, 800, 3), 45, np.uint8)
        cv2.putText(banner, title, (10,23), 0, .5, (255,255,255), 1, cv2.LINE_AA)
        panel = np.vstack([banner, *rows])
        if viewer is not None:
            cv2.imshow(window, panel)
            cv2.waitKey(1)
            last_display = time.monotonic()
        if source is None:
            return
        cv2.imwrite(str(out / (stage + "_panel.png")), panel)
        np.savez_compressed(out / (stage + ".npz"), **raw)
        report.setdefault("vision", []).append(dict(
            stage=stage, source=source, xyz_m={k:v.tolist() for k,v in estimates.items()},
            previous_m=None if previous is None else previous.tolist()))
        if selected is None:
            raise RuntimeError(f"{stage}: missing {source} RGB-D target")
        print(stage, source, selected.round(5), flush=True)
        return selected, raw[source + "_rgb"]

    def refine(step, previous):
        if step == 1 and args.approach_shift_mm:
            data.joint(model.body("snack").jntadr[0]).qpos[1] += args.approach_shift_mm / 1000
        mj.mj_forward(model, data)
        point, _ = cameras(f"approach_{step * 30}mm", "wrist", previous)
        if np.linalg.norm(point - previous) > .02:
            raise RuntimeError("Target moved over 20 mm during approach")
        return point

    def locate(filename, camera="top"):
        if camera == "head_review":
            point, rgb = cameras(filename, "head")
            if filename == "detection":
                cv2.imwrite(str(out / "raw.png"), rgb[:, :, ::-1])
            cv2.imwrite(str(out / (filename + ".png")), rgb[:, :, ::-1])
            return point, rgb
        rgb, depth = observe(camera)
        if filename == "detection":
            cv2.imwrite(str(out / "raw.png"), rgb[:, :, ::-1])
        target = red_target(model, data, rgb, depth)
        print(filename, camera, target.round(4), flush=True)
        cv2.imwrite(str(out / (filename + ".png")), rgb[:, :, ::-1])
        return target, rgb

    video = None
    report = {}

    loop = None

    def show_motion(stage=None):
        if video:
            video.write(render("view")[:, :, ::-1].copy())
        if viewer is not None:
            if not viewer.is_running():
                raise RuntimeError("Viewer closed")
            viewer.sync()
            if args.from_head and time.monotonic() - last_display > .3:
                cameras(stage or phase)
            time.sleep(.04)

    def reobserve():
        nonlocal phase
        phase = "raise wrist"
        # Inject a disturbance into the scene only. Planning receives a fresh image.
        data.joint(model.body("snack").jntadr[0]).qpos[:2] += (
            np.array([args.target_shift_x_mm, args.target_shift_mm]) / 1000
        )
        mj.mj_forward(model, data)
        if args.wrist_guided:
            print("Raising wrist to observation pose", flush=True)
            q, pre, observation = aim_wrist(model, data, target, show_motion, loop, args.from_head)
            if args.from_head:
                updated, rgb = cameras("wrist_detection", "wrist", target)
                phase = "wrist observation"
            else:
                rgb, depth = observe("wrist_review")
                updated = wrist_box_center(model, data, rgb, depth)
            cv2.imwrite(str(out / "wrist_detection.png"), rgb[:, :, ::-1])
            report["wrist_reacquired"] = True
            report["observation_arm_rad"] = observation.tolist()
            print("Wrist RGB-D", updated, flush=True)
            if args.from_head:
                for _ in range(12):
                    show_motion()
            else:
                preview_joint_motion(model, data, q, observation, pre, show_motion)
        else:
            updated, _ = locate("pregrasp_detection")
        change = float(np.linalg.norm(updated - target))
        report.update(pregrasp_target_m=updated.tolist(), correction_mm=1000 * change)
        if change > 0.04:
            raise RuntimeError("Target moved more than 40 mm before contact")
        return updated

    try:
        if args.aimdk:
            from .sim_aimdk import RetailLoop
            loop = RetailLoop(model, data)
        if args.from_head:
            report["head_rad"] = [float(data.joint(n).qpos[0]) for n in ("head_yaw_joint", "head_pitch_joint")]
        target, rgb = locate("detection", "head_review" if args.from_head else "top")
        report["initial_target_m"] = target.tolist()
        print("RGB-D", target)
        if args.video:
            video = cv2.VideoWriter(
                str(out / "pick.mp4"), cv2.VideoWriter_fourcc(*"mp4v"), 20, (640, 480)
            )
            if not video.isOpened():
                raise RuntimeError("Cannot open video writer")
            for _ in range(20):
                video.write(rgb[:, :, ::-1])
        if args.from_head:
            report["base_shift_mm"] = [0., 0.]
            report["head_camera"] = "head_review"
            report["start_arm_rad"] = data.qpos[model.jnt_qposadr[model.joint("right_shoulder_pitch_joint").id + np.arange(7)]].tolist()
            for _ in range(12):
                show_motion()
            target = reobserve()
        elif args.straight_pick:
            # The fixed fixture center is the nominal operating point for this arm.
            shift = target[:2] - np.array([.49, -.27])
            length = np.linalg.norm(shift)
            if length > .06:
                shift *= .06 / length
            base_xy = data.joint("floating_base_joint").qpos[:2]
            origin = base_xy.copy()
            for axis in (1, 0):
                steps = max(2, int(np.ceil(abs(shift[axis]) / .0015)))
                for coordinate in np.linspace(origin[axis], origin[axis] + shift[axis], steps+1)[1:]:
                    base_xy[axis] = coordinate
                    mj.mj_forward(model, data)
                    if video:
                        video.write(render("view")[:, :, ::-1].copy())
            report["base_shift_mm"] = (1000 * (base_xy - origin)).tolist()
            target, _ = locate("after_base_alignment")
            report["target_after_base_alignment_m"] = target.tolist()
        phase = "pregrasp"
        success, rise, contacts = execute(
            model,
            data,
            target,
            out,
            video,
            render,
            reobserve=reobserve if args.closed_loop and not args.from_head else None,
            transition=show_motion if args.from_head else None,
            straight_report=report if args.straight_pick else None,
            viewer=viewer, loop=loop, recheck=refine if args.from_head else None,
            monitor=cameras if args.from_head else None,
        )
        if args.closed_loop:
            report.update(
                physics_pass=success,
                physics_rise_mm=1000 * rise,
                contacts=sorted(contacts),
            )
            after, _ = locate("hold_detection", "head_review" if args.from_head else "top")
            delta = after - np.asarray(report.get("final_target_m", report["pregrasp_target_m"]))
            report.update(
                postlift_target_m=after.tolist(),
                visual_rise_mm=1000 * delta[2],
                visual_xy_shift_mm=1000 * float(np.linalg.norm(delta[:2])),
            )
            if delta[2] < 0.04 or np.linalg.norm(delta[:2]) > 0.025:
                raise RuntimeError(
                    "RGB-D did not confirm that the box lifted with the gripper"
                )
        if not success:
            raise RuntimeError(f"Failed grasp: {contacts}")
        report["status"] = "success"
        if viewer is not None:
            print("Hold complete", flush=True)
            for _ in range(45):
                if not viewer.is_running():
                    break
                viewer.sync()
                if args.from_head:
                    cv2.waitKey(1)
                time.sleep(.04)
    except (RuntimeError, ValueError) as exc:
        report.update(status="failed", reason=str(exc))
        raise
    finally:
        if loop:
            loop.close()
            report["aimdk_commands"] = loop.sequence
        if video:
            video.release()
        renderer.close()
        if viewer is not None:
            if args.from_head:
                cv2.destroyAllWindows()
            viewer.close()
            time.sleep(.35)
        if args.closed_loop:
            (out / "closed_loop.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Rise: {rise * 1000:.1f} mm")
    print("PASS: both fingers in contact after hold")


def red_target(model, data, rgb, depth, camera_name="top"):
    mask = cv2.inRange(rgb, (100, 0, 0), (255, 140, 140))
    count, labels, stats, centers = cv2.connectedComponentsWithStats(mask)
    if count < 2:
        raise RuntimeError("No red box")
    idx = 1 + np.argmax(stats[1:, 4])
    if stats[idx, 4] < 30:
        raise RuntimeError("Red box mask is too small")
    x, y, w, h, _area = stats[idx]
    u, v = centers[idx]
    samples = depth[labels == idx]
    samples = samples[np.isfinite(samples) & (samples > 0)]
    if len(samples) < max(30, stats[idx, 4] / 2):
        raise RuntimeError("Insufficient box depth")
    z = np.median(samples)
    f = 240 / np.tan(np.deg2rad(model.camera(camera_name).fovy[0]) / 2)
    camera = data.camera(camera_name)
    target = camera.xpos + camera.xmat.reshape(3, 3) @ np.array(
        [(u - 319.5) * z / f, (239.5 - v) * z / f, -z]
    )
    target[2] -= 0.055
    cv2.rectangle(rgb, (x, y), (x + w, y + h), (0, 255, 80), 2)
    cv2.drawMarker(rgb, (round(u), round(v)), (255, 255, 255))
    return target


def preview_joint_motion(model, data, q, start, goal, show_motion, loop=None, *, direct_path=None):
    live = data
    data = copy.copy(data)

    def clear(path):
        for angles in path:
            data.qpos[q] = angles
            mj.mj_forward(model, data)
            for contact in data.contact:
                bodies = [model.body(model.geom_bodyid[g]).name for g in contact.geom]
                if ("world" in bodies or "snack" in bodies) and any(
                        name.startswith(("R_", "right_wrist", "right_elbow")) for name in bodies):
                    return False
        return True

    # Bend the path just enough to clear the tray. Keep the wrist turning
    # continuously instead of returning all wrist axes to zero at a waypoint.
    t = np.linspace(0., 1., 81)[:, None]
    t = t*t*(3-2*t)
    direct = start + t*(goal-start)
    path = direct
    if direct_path is not None:
        path = direct_path
        if not clear(path):
            raise RuntimeError("Direct reach blocked by tray or product")
        hand = data.body("R_omnipicker_base_link")
        forward = []
        for angles in path:
            data.qpos[q] = angles
            mj.mj_kinematics(model, data)
            forward.append(hand.xpos[0] + .14 * hand.xmat[2])
        print(f"TCP forward {forward[0]*1000:.1f} -> {forward[-1]*1000:.1f} mm, "
              f"max retreat {max(np.maximum.accumulate(forward)-forward)*1000:.2f} mm", flush=True)
    elif len(q) == 7 and not clear(direct):
        mid = (start + goal) / 2
        bounds = model.jnt_range[model.joint("right_shoulder_pitch_joint").id + np.arange(7)]
        candidates = []
        for pitch in (mid[0], 0., .25, .45, .8):
            for roll in (mid[1], -.65, -.95, -.3):
                for flex in (mid[3], -1.5, -1.95, -2.25):
                    via = mid.copy()
                    via[[0, 1, 3]] = pitch, roll, flex
                    candidates.append(via)
        for via in sorted(candidates, key=lambda x: np.linalg.norm(x-mid)):
            path = direct + 4*t*(1-t)*(via-mid)
            if np.all((path >= bounds[:, 0]) & (path <= bounds[:, 1])) and clear(path):
                break
        else:
            raise RuntimeError("No clear wrist path around tray")
    print("Path peak step (deg)", np.degrees(np.max(abs(np.diff(path, axis=0)))), flush=True)
    for target in path:
        if loop:
            loop.move(target)
        else:
            live.qpos[q] = target
            mj.mj_forward(model, live)
        show_motion()


GRASP_ROTATION = np.array([[0, 0, 1], [0, -1, 0], [1, 0, 0]])


def grasp_ik(model, plan, arm, goal, seed):
    hand = plan.body("R_omnipicker_base_link")
    q = model.jnt_qposadr[arm]

    def residual(angles):
        plan.qpos[q] = angles
        mj.mj_kinematics(model, plan)
        rot = hand.xmat.reshape(3, 3)
        return np.r_[hand.xpos + .14 * rot[:, 2] - goal,
                     .1 * (rot - GRASP_ROTATION).flatten()]

    result = least_squares(residual, seed, bounds=model.jnt_range[arm].T)
    if np.linalg.norm(result.fun) > .002:
        raise RuntimeError("Unreachable grasp pose")
    return result.x


def aim_wrist(model, data, target, show_motion, loop=None, direct=False):
    """Offline observation IK: aim from above and behind the initial target."""
    joints = [model.joint("right_shoulder_pitch_joint").id + i for i in range(7)]
    q = model.jnt_qposadr[joints]
    live = data
    data = copy.copy(data)
    seed = loop.start_segment() if loop else data.qpos[q].copy()
    if direct:
        # Observe on the grasp axis, leaving room to extend after wrist refinement.
        goal = grasp_ik(model, data, joints, target - [.17, 0, 0],
                        [-.3, -.25, 0, -1.45, 0, .1, 0])
        t = np.linspace(0., 1., 81)[:, None]
        t = t*t*(3-2*t)
        path = seed + t*(goal-seed)
        # Flex the elbow before reaching forward so the fingers rise inside the tray edge.
        path[:, 0] += .8*t[:, 0]*(1-t[:, 0])
        preview_joint_motion(model, live, q, seed, goal, show_motion, loop, direct_path=path)
        return q, seed, goal
    desired = target + np.array([-.135, 0., .195])
    direction = (target - desired) / np.linalg.norm(target - desired)

    def error(angles):
        data.qpos[q] = angles
        mj.mj_kinematics(model, data)
        mj.mj_camlight(model, data)
        camera = data.camera("wrist_review")
        return np.r_[camera.xpos - desired,
                     .12 * (-camera.xmat.reshape(3, 3)[:, 2] - direction),
                     .0005 * (angles - seed)]

    guess = seed if np.linalg.norm(seed) > .01 else [-.3, -.25, 0., -1.45, 0., .1, 0.]
    result = least_squares(error, guess, bounds=model.jnt_range[joints].T, max_nfev=200)
    error(result.x)
    if np.linalg.norm(result.fun[:3]) > .02 or np.linalg.norm(result.fun[3:6]) > .025:
        raise RuntimeError("Wrist observation pose unreachable")
    preview_joint_motion(model, live, q, seed, result.x, show_motion, loop)
    return q, seed, result.x


def wrist_box_center(model, data, rgb, depth, camera_name="wrist_review"):
    # This synthetic fixture is a red, upright 110 mm tall carton.
    red, green, blue = cv2.split(rgb)
    mask = ((red > 90) & (red > 1.8 * np.maximum(green, blue)) & (depth < .9)).astype(np.uint8)
    mask = cv2.erode(mask, np.ones((3, 3), np.uint8))
    v, u = np.nonzero((mask != 0) & np.isfinite(depth) & (depth > 0))
    if len(u) < 50:
        raise RuntimeError("Wrist camera did not reacquire the red box")
    z = depth[v, u]
    h, w = depth.shape
    cam = data.camera(camera_name)
    f = .5*h / np.tan(np.deg2rad(model.camera(camera_name).fovy[0]) / 2)
    points = np.column_stack(((u-(w-1)/2)*z/f, ((h-1)/2-v)*z/f, -z))
    world = points @ cam.xmat.reshape(3, 3).T + cam.xpos
    top = np.percentile(world[:, 2], 98)
    face = world[world[:, 2] > top-.003]
    if len(face) < 30:
        raise RuntimeError("Wrist view lacks usable box top depth")
    center = .5*(np.percentile(face, 1, axis=0) + np.percentile(face, 99, axis=0))
    center[2] = top-.055
    cv2.rectangle(rgb,(int(u.min()),int(v.min())),(int(u.max()),int(v.max())),(0,255,80),2)
    return center


def build_model(scene, offset_mm=0, front_offset_mm=0, head_camera=False):
    spec = mj.MjSpec.from_file(str(scene))
    mount = wrist_from_optical()
    spec.body("right_wrist_roll_link").add_camera(
        name="wrist_review", pos=mount[:3, 3],
        xyaxes=np.r_[mount[:3, 0], -mount[:3, 1]], fovy=65)
    if head_camera:
        urdf = ET.parse(Path(scene).with_name("X2-Ultra_omnipicker.urdf"))
        origin = urdf.find("joint[@name='rgbd_head_front_joint']/origin")
        rotation = Rotation.from_euler("xyz", np.fromstring(origin.get("rpy"), sep=" ")).as_matrix()
        spec.body("head_pitch_link").add_camera(
            name="head_review", pos=np.fromstring(origin.get("xyz"), sep=" "),
            xyaxes=np.r_[-rotation[:, 0], rotation[:, 1]], fovy=65)
    world = spec.worldbody
    world.add_camera(name="top", pos=[0.49, -0.27, 1.38], fovy=45)
    world.add_camera(
        name="view",
        pos=[0.82, -1.05, 1.27],
        xyaxes=[0.78, 0.44, 0, -0.13, 0.23, 0.83],
        fovy=42,
    )
    world.add_geom(
        type=mj.mjtGeom.mjGEOM_BOX,
        size=[0.12, 0.14, 0.02],
        pos=[0.51, -0.27, 0.87],
        rgba=[0.32, 0.36, 0.44, 1],
    )
    box = world.add_body(name="snack", pos=[0.49 + front_offset_mm / 1000, -0.27 + offset_mm / 1000, 0.945])
    box.add_freejoint()
    box.add_geom(
        type=mj.mjtGeom.mjGEOM_BOX,
        size=[0.028, 0.024, 0.055],
        mass=0.06,
        rgba=[0.97, 0.025, 0.08, 1],
        condim=4,
        friction=[1.0, 0.015, 0.0001],
    )
    model = spec.compile()
    model.opt.cone = mj.mjtCone.mjCONE_ELLIPTIC
    model.opt.impratio = 500
    model.geom_solref[-1, 0] = 0.002
    model.geom_priority[-1] = 1
    return model


def execute(
    model, data, target, out=None, video=None, render=None, *,
    reobserve=None, straight_report=None, viewer=None, transition=None, loop=None, recheck=None, monitor=None,
):
    arm = model.joint("right_shoulder_pitch_joint").id + np.arange(7)
    q = model.jnt_qposadr[arm]
    hand = data.body("R_omnipicker_base_link")
    rotation = GRASP_ROTATION

    def tcp():
        return hand.xpos + .14 * hand.xmat.reshape(3, 3)[:, 2]

    plan = copy.copy(data)

    def solve(goal, seed):
        return grasp_ik(model, plan, arm, goal, seed)

    setback = np.array([.09, 0., 0.])
    pre_tcp = target - setback
    initial_arm = loop.start_segment() if loop else data.qpos[q].copy()
    if transition:
        origin = tcp().copy()
        reach = [initial_arm]
        for t in np.linspace(0., 1., 41)[1:]:
            reach.append(solve(origin + t*t*(3-2*t)*(pre_tcp-origin), reach[-1]))
        pre = reach[-1]
        print("Moving to pregrasp", flush=True)
        for opening in np.linspace(0, .8, 12):
            if loop:
                loop.move(initial_arm, opening / .8)
            else:
                data.qpos[q] = initial_arm
                data.joint("R_claw_joint").qpos[0] = -opening
                data.joint("R_hand_wide1_joint").qpos[0] = opening
                mj.mj_forward(model, data)
            transition()
        preview_joint_motion(model, data, q, initial_arm, pre, transition, loop, direct_path=reach)
    else:
        pre = solve(pre_tcp, [-.3, -.25, 0, -1.45, 0, .1, 0])
    if not loop:
        data.qpos[q] = pre
        data.joint("R_claw_joint").qpos[0] = -0.8
        data.joint("R_hand_wide1_joint").qpos[0] = 0.8
    if reobserve is not None:
        target = reobserve()

    if straight_report is not None:
        # Each pregrasp correction moves along one axis at the original setback.
        stages = []
        position, angles = pre_tcp.copy(), pre

        def add_line(name, goal, opening, steps):
            nonlocal position, angles
            distance = np.linalg.norm(goal - position)
            count = max(1, int(np.ceil(distance / .008)))
            path = [angles]
            for fraction in np.linspace(0., 1., count + 1)[1:]:
                path.append(solve(position + fraction * (goal - position), path[-1]))
            stages.append((name, np.stack(path), opening, steps, (position, goal)))
            position, angles = goal, path[-1]

        new_pre = target - setback
        for axis in (1, 0, 2):
            if abs(new_pre[axis] - position[axis]) < 1e-6:
                continue
            corrected = position.copy()
            corrected[axis] = new_pre[axis]
            add_line(("align_x", "align_y", "align_z")[axis], corrected, -.8, 450)
        if recheck:
            add_line("approach_1", target - [.06, 0, 0], -.8, 300)
        else:
            add_line("approach", target, -.8, 900)
        straight_report["cartesian_segments"] = []

    def finish_pick():
        stages.append(("close", np.stack([angles, angles]), 0, 500, None))
        add_line("lift", target + [0, 0, .075], 0, 900)
        stages.append(("hold", np.stack([angles, angles]), 0, 500, None))

    if straight_report is not None:
        if not recheck:
            finish_pick()
    else:
        grasp = solve(target, pre)
        lift = solve(target + [0, 0, .075], grasp)
        stages = [
            ("approach", np.stack([pre, grasp]), -.8, 800, None),
            ("close", np.stack([grasp, grasp]), 0, 500, None),
            ("lift", np.stack([grasp, lift]), 0, 900, None),
            ("hold", np.stack([lift, lift]), 0, 500, None),
        ]
    if not loop:
        data.qpos[q] = pre
    mj.mj_forward(model, data)
    snack = data.body("snack")
    fixed = data.qpos.copy()
    # Prescribe robot motion except for the two finger joints. The box is free.
    held = np.arange(model.joint("R_claw_joint").qposadr[0])
    initial = snack.xpos.copy()
    scoring_position = initial
    first_tick = 0 if straight_report is None else 1
    while stages:
        name, path, opening, steps, line = stages.pop(0)
        maximum_error = 0.
        max_angle = 0.
        for i in range(first_tick, first_tick + steps):
            t = i / steps
            fraction = t*t*(3-2*t)
            progress = fraction * (len(path)-1)
            index = min(int(progress), len(path)-2)
            start, end = path[index:index+2]
            fixed[q] = start + (end-start) * (progress-index)
            velocity = (
                (end - start) * (len(path)-1) * 6 * t * (1 - t)
                / (steps * model.opt.timestep)
            )
            if loop:
                loop.move(fixed[q], -opening / .8, velocity)
            else:
                data.qpos[held] = fixed[held]
                data.qvel[: model.jnt_dofadr[arm[0]]] = 0
                data.qvel[model.jnt_dofadr[arm]] = velocity
                data.actuator("motor_R_claw_joint").ctrl[0] = opening
                mj.mj_step(model, data)
            if line is not None:
                line_start, line_end = line
                expected = line_start + fraction * (line_end - line_start)
                maximum_error = max(maximum_error, float(np.linalg.norm(tcp() - expected)))
                relative = rotation.T @ hand.xmat.reshape(3, 3)
                angle = np.arccos(np.clip((np.trace(relative) - 1) / 2, -1, 1))
                max_angle = max(max_angle, float(np.degrees(angle)))
            if video and i % 50 == 0:
                frame = render("view")[:, :, ::-1].copy()
                cv2.putText(
                    frame,
                    name.upper(),
                    (18, 34),
                    cv2.FONT_HERSHEY_SIMPLEX,
                    0.75,
                    (0, 0, 0),
                    2,
                )
                video.write(frame)
            if viewer is not None and i % 20 == 0:
                if not viewer.is_running():
                    raise RuntimeError("Viewer closed")
                viewer.sync()
                if monitor and i % 160 == 0:
                    monitor(name)
                time.sleep(.02)
        if line is not None:
            straight_report["cartesian_segments"].append({
                "phase": name,
                "delta_mm": (1000 * (line[1] - line[0])).tolist(),
                "max_error_mm": 1000 * maximum_error,
                "max_orientation_error_deg": max_angle,
            })
            if maximum_error > .003 or max_angle > 3:
                raise RuntimeError(
                    f"{name} exceeded Cartesian tolerance: "
                    f"{maximum_error*1000:.1f} mm, {max_angle:.1f} degrees"
                )
        if out:
            print(name, snack.xpos)
            cv2.imwrite(str(out / (name + ".png")), render("view")[:, :, ::-1])
        if name in ("approach_1", "approach_2"):
            step = int(name[-1])
            target = recheck(step, target)
            angles = loop.start_segment() if loop else data.qpos[q].copy()
            position = tcp().copy()
            if step == 1:
                add_line("approach_2", target - [.03, 0, 0], -.8, 300)
            else:
                scoring_position = snack.xpos.copy()
                straight_report["final_target_m"] = target.tolist()
                add_line("approach", target, -.8, 300)
                finish_pick()
    # Ground truth is used only for scoring.
    contacts = set()
    for contact in data.contact:
        names = {model.body(model.geom(g).bodyid[0]).name for g in contact.geom}
        if "snack" in names:
            contacts.update(names)
    rise = snack.xpos[2] - initial[2]
    fingers = {"R_hand_narrow3_Link", "R_hand_wide3_Link"}
    success = rise >= 0.04 and fingers.issubset(contacts) and "world" not in contacts
    if out:
        print(f"Localization error: {np.linalg.norm(scoring_position - target) * 1000:.2f} mm")
    return bool(success), float(rise), contacts


if __name__ == "__main__":
    main()
