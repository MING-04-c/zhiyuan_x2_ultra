"""离线 X2 双臂拖动示教。无 ROS、真机控制或回放接口。"""

import argparse
import json
import os
import time
from pathlib import Path
from threading import Event

import mujoco as mj
import numpy as np

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "sim_mujoco").is_dir())
SCENE = ROOT / "sim_mujoco/configuration/robot/x2_urdf_v1.4/scene.xml"


def build():
    spec = mj.MjSpec.from_file(str(SCENE))
    # Remove references before fixing all joints outside the arms.
    for group in (spec.sensors, spec.actuators, spec.equalities):
        for item in list(group):
            spec.delete(item)
    for joint in list(spec.joints):
        if not any(part in joint.name for part in ("shoulder", "elbow", "wrist")):
            spec.delete(joint)
    for body in spec.bodies:
        if body.name != "world":
            body.gravcomp = 1.0
    model = spec.compile()
    if model.nv != 14 or model.nu:
        raise RuntimeError("模型不匹配，需要左右各 7 个自由度")
    model.dof_damping[:] = [4, 4, 2, 2, .45, .45, .3] * 2
    model.dof_frictionloss[:] = 0
    model.opt.integrator = mj.mjtIntegrator.mjINT_IMPLICITFAST
    data = mj.MjData(model)
    mj.mj_forward(model, data)
    return model, data


def save(model, data, directory):
    directory.mkdir(parents=True, exist_ok=True)
    path = directory / f"pose_{time.time_ns()}.json"
    pose = {"simulation_only": True, "model": "x2_urdf_v1.4",
            "joint_rad": {model.joint(i).name: float(q) for i, q in enumerate(data.qpos)}}
    path.write_text(json.dumps(pose, indent=2) + "\n")
    return path


def check(model, data):
    import tempfile
    for side in ("left", "right"):
        mj.mj_resetData(model, data)
        mj.mj_forward(model, data)
        wrist = data.body(side + "_wrist_roll_link")
        start = wrist.xpos.copy()
        wrist.xfrc_applied[0] = 4
        mj.mj_step(model, data, nstep=400)
        wrist.xfrc_applied[:] = 0
        mj.mj_step(model, data, nstep=1500)
        end = wrist.xpos.copy()
        mj.mj_step(model, data, nstep=1000)
        travel = np.linalg.norm(end - start)
        drift = np.linalg.norm(end - wrist.xpos)
        print(f"{side} 位移 {travel*1000:.2f} mm，稳定后 1 秒漂移 {drift*1000:.3f} mm")
        if not (travel > .01 and drift < .001):
            raise RuntimeError("拖动或保持检查失败")
    with tempfile.TemporaryDirectory() as directory:
        result = json.loads(save(model, data, Path(directory)).read_text())
        np.testing.assert_allclose(list(result["joint_rad"].values()), data.qpos)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    model, data = build()
    if args.check:
        return check(model, data)
    import mujoco.viewer as viewer
    capture = Event()
    print("仅仿真。双击选腕部，Ctrl + 右键拖动，松手稳定后按 K 保存。", flush=True)
    with viewer.launch_passive(model, data, key_callback=lambda k: capture.set() if k == 75 else None,
                               show_left_ui=False, show_right_ui=False) as view:
        with view.lock():
            view.cam.lookat[:] = [.1, 0, .9]
            view.cam.distance = 1.65
            view.cam.azimuth = 155
            view.cam.elevation = -15
        while view.is_running():
            start = time.monotonic()
            view.sync()
            mj.mj_step(model, data, nstep=8)
            if capture.is_set():
                capture.clear()
                if np.max(np.abs(data.qvel)) > .02:
                    print("手臂仍在运动，稳定后再按 K", flush=True)
                else:
                    data_dir = Path(os.environ.get("X2_DATA_DIR", ROOT.parent.parent / "x2_data"))
                    print(save(model, data, data_dir / "out/drag_sim"), flush=True)
            time.sleep(max(0, 8 * model.opt.timestep - (time.monotonic() - start)))


if __name__ == "__main__":
    main()
