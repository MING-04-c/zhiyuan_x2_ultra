"""RGB-D box picking in the X2 retail scene, offline only."""

import argparse
import json
import os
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
    args = parser.parse_args()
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
    out = args.out or root / "log/x2_pick_place" / name
    out.mkdir(parents=True, exist_ok=True)
    print(out)
    try:
        run(scene, out, args)
    except RuntimeError as exc:
        parser.exit(1, f"Grasp failed: {exc}\n")


def run(scene, out, args):
    model = build_model(scene, args.offset_mm, args.front_offset_mm)
    data = mj.MjData(model)
    mj.mj_forward(model, data)
    renderer = mj.Renderer(model, height=480, width=640)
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

    def locate(filename):
        rgb, depth = observe()
        if filename == "detection":
            cv2.imwrite(str(out / "raw.png"), rgb[:, :, ::-1])
        target = red_target(model, data, rgb, depth)
        cv2.imwrite(str(out / (filename + ".png")), rgb[:, :, ::-1])
        return target, rgb

    video = None
    report = {}

    def reobserve():
        # Inject a disturbance into the scene only. Planning receives a fresh image.
        data.joint(model.body("snack").jntadr[0]).qpos[:2] += (
            np.array([args.target_shift_x_mm, args.target_shift_mm]) / 1000
        )
        mj.mj_forward(model, data)
        if args.wrist_guided:
            def show_motion():
                if video:
                    video.write(render("view")[:, :, ::-1].copy())

            q, pre, observation = aim_wrist(model, data, target, show_motion)
            rgb, depth = observe("wrist_review")
            updated = wrist_box_center(model, data, rgb, depth)
            cv2.imwrite(str(out / "wrist_detection.png"), rgb[:, :, ::-1])
            report["wrist_reacquired"] = True
            report["observation_arm_rad"] = observation.tolist()
            preview_joint_motion(model, data, q, observation, pre, show_motion)
        else:
            updated, _ = locate("pregrasp_detection")
        change = float(np.linalg.norm(updated - target))
        report.update(pregrasp_target_m=updated.tolist(), correction_mm=1000 * change)
        if change > 0.04:
            raise RuntimeError("Target moved more than 40 mm before contact")
        return updated

    try:
        target, rgb = locate("detection")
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
        if args.straight_pick:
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
        success, rise, contacts = execute(
            model,
            data,
            target,
            out,
            video,
            render,
            reobserve=reobserve if args.closed_loop else None,
            straight_report=report if args.straight_pick else None,
        )
        if args.closed_loop:
            report.update(
                physics_pass=success,
                physics_rise_mm=1000 * rise,
                contacts=sorted(contacts),
            )
            after, _ = locate("hold_detection")
            delta = after - np.asarray(report["pregrasp_target_m"])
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
    except RuntimeError as exc:
        report.update(status="failed", reason=str(exc))
        raise
    finally:
        if video:
            video.release()
        renderer.close()
        if args.closed_loop:
            (out / "closed_loop.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Rise: {rise * 1000:.1f} mm")
    print("PASS: both fingers in contact after hold")


def red_target(model, data, rgb, depth):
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
    f = 240 / np.tan(np.deg2rad(model.camera("top").fovy[0]) / 2)
    camera = data.camera("top")
    target = camera.xpos + camera.xmat.reshape(3, 3) @ np.array(
        [(u - 319.5) * z / f, (239.5 - v) * z / f, -z]
    )
    target[2] -= 0.055
    cv2.rectangle(rgb, (x, y), (x + w, y + h), (0, 255, 80), 2)
    cv2.drawMarker(rgb, (round(u), round(v)), (255, 255, 255))
    return target


def preview_joint_motion(model, data, q, start, goal, show_motion):
    for t in np.linspace(0, 1, 25):
        data.qpos[q] = start + (goal-start) * t*t*(3-2*t)
        mj.mj_forward(model, data)
        show_motion()


def aim_wrist(model, data, target, show_motion):
    """Offline observation IK: aim from above and behind the initial target."""
    joints = [model.joint("right_shoulder_pitch_joint").id + i for i in range(7)]
    q = model.jnt_qposadr[joints]
    seed = data.qpos[q].copy()
    desired = target + np.array([-.10, 0., .15])
    direction = (target - desired) / np.linalg.norm(target - desired)

    def error(angles):
        data.qpos[q] = angles
        mj.mj_kinematics(model, data)
        mj.mj_camlight(model, data)
        camera = data.camera("wrist_review")
        return np.r_[camera.xpos - desired,
                     .12 * (-camera.xmat.reshape(3, 3)[:, 2] - direction),
                     .0005 * (angles - seed)]

    result = least_squares(error, seed, bounds=model.jnt_range[joints].T, max_nfev=200)
    error(result.x)
    if np.linalg.norm(result.fun[:3]) > .02 or np.linalg.norm(result.fun[3:6]) > .025:
        raise RuntimeError("Wrist observation pose unreachable")
    preview_joint_motion(model, data, q, seed, result.x, show_motion)
    return q, seed, result.x


def wrist_box_center(model, data, rgb, depth):
    # This synthetic fixture is a red, upright 110 mm tall carton.
    mask = cv2.inRange(rgb, (100, 0, 0), (255, 140, 140))
    mask = cv2.erode(mask, np.ones((3, 3), np.uint8))
    v, u = np.nonzero((mask != 0) & np.isfinite(depth) & (depth > 0))
    if len(u) < 50:
        raise RuntimeError("Wrist camera did not reacquire the red box")
    z = depth[v, u]
    h, w = depth.shape
    cam = data.camera("wrist_review")
    f = .5*h / np.tan(np.deg2rad(model.camera("wrist_review").fovy[0]) / 2)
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


def build_model(scene, offset_mm=0, front_offset_mm=0):
    spec = mj.MjSpec.from_file(str(scene))
    mount = wrist_from_optical()
    spec.body("right_wrist_roll_link").add_camera(
        name="wrist_review", pos=mount[:3, 3],
        xyaxes=np.r_[mount[:3, 0], -mount[:3, 1]], fovy=65)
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
    reobserve=None, straight_report=None,
):
    arm = model.joint("right_shoulder_pitch_joint").id + np.arange(7)
    q = model.jnt_qposadr[arm]
    hand = data.body("R_omnipicker_base_link")
    rotation = np.array([[0, 0, 1], [0, -1, 0], [1, 0, 0]])

    def tcp():
        return hand.xpos + .14 * hand.xmat.reshape(3, 3)[:, 2]

    def solve(goal, seed):
        def residual(angles):
            data.qpos[q] = angles
            mj.mj_kinematics(model, data)
            rot = hand.xmat.reshape(3, 3)
            return np.r_[
                tcp() - goal, 0.1 * (rot - rotation).flatten()
            ]

        result = least_squares(residual, seed, bounds=model.jnt_range[arm].T)
        if np.linalg.norm(result.fun) > 0.002:
            raise RuntimeError("Unreachable")
        return result.x

    setback = np.array([.09, 0., 0.])
    pre_tcp = target - setback
    pre = solve(pre_tcp, [-0.3, -0.25, 0, -1.45, 0, 0.1, 0])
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
        add_line("approach", target, -.8, 900)
        stages.append(("close", np.stack([angles, angles]), 0, 500, None))
        add_line("lift", target + [0, 0, .075], 0, 900)
        stages.append(("hold", np.stack([angles, angles]), 0, 500, None))
        straight_report["cartesian_segments"] = []
    else:
        grasp = solve(target, pre)
        lift = solve(target + [0, 0, .075], grasp)
        stages = [
            ("approach", np.stack([pre, grasp]), -.8, 800, None),
            ("close", np.stack([grasp, grasp]), 0, 500, None),
            ("lift", np.stack([grasp, lift]), 0, 900, None),
            ("hold", np.stack([lift, lift]), 0, 500, None),
        ]
    data.qpos[q] = pre
    mj.mj_forward(model, data)
    snack = data.body("snack")
    fixed = data.qpos.copy()
    # Prescribe robot motion except for the two finger joints. The box is free.
    held = np.arange(model.joint("R_claw_joint").qposadr[0])
    initial = snack.xpos.copy()
    first_tick = 0 if straight_report is None else 1
    for name, path, opening, steps, line in stages:
        maximum_error = 0.
        max_angle = 0.
        for i in range(first_tick, first_tick + steps):
            t = i / steps
            fraction = t*t*(3-2*t)
            progress = fraction * (len(path)-1)
            index = min(int(progress), len(path)-2)
            start, end = path[index:index+2]
            fixed[q] = start + (end-start) * (progress-index)
            data.qpos[held] = fixed[held]
            data.qvel[: model.jnt_dofadr[arm[0]]] = 0
            data.qvel[model.jnt_dofadr[arm]] = (
                (end - start) * (len(path)-1) * 6 * t * (1 - t)
                / (steps * model.opt.timestep)
            )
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
        print(f"Error: {np.linalg.norm(initial - target) * 1000:.2f} mm")
    return bool(success), float(rise), contacts


if __name__ == "__main__":
    main()
