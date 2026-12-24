"""Offline head-to-wrist visual servo with prescribed arm and dynamic gripper."""
from collections import deque
from pathlib import Path

import cv2
import mujoco as mj
import numpy as np

from sim_bottle_servo import (
    PACKAGE, JOINTS, RIGHT, Geometry, BottleServo, analyze, load_plan, render,
    resolve_phase, tcp_pose,
)
from observation_path import MODEL

DIAMETER = 69.
FINGERS = {'R_hand_narrow3_Link', 'R_hand_wide3_Link'}


class Scene:
    def __init__(self, q, center, video=None, viewer=False):
        spec = mj.MjSpec.from_file(str(MODEL))
        world = spec.worldbody
        world.add_geom(name='table', type=mj.mjtGeom.mjGEOM_BOX,
                       size=[.13, .15, .02], pos=center - [0, 0, .12])
        bottle = world.add_body(name='bottle', pos=center)
        bottle.add_freejoint()
        world.add_camera(name='view', pos=[0.86, -1.12, 1.28], xyaxes=[.78, .44, 0, -.13, .23, .83], fovy=42)
        bottle.add_geom(type=mj.mjtGeom.mjGEOM_CYLINDER, size=[DIAMETER/2000, .10, 0.],
                        mass=.15, condim=4, friction=[1., .015, .0001], priority=1,
                        solref=[.002, 1.])
        self.model = model = spec.compile()
        model.opt.cone = mj.mjtCone.mjCONE_ELLIPTIC
        model.opt.impratio = 500
        self.data = data = mj.MjData(model)
        self.renderer = mj.Renderer(model, height=480, width=640) if video else None
        self.viewer = None
        if viewer:
            import mujoco.viewer
            self.viewer = mujoco.viewer.launch_passive(model, data)
        self.writer = cv2.VideoWriter(str(video), cv2.VideoWriter_fourcc(*'mp4v'), 20, (640, 480)) if video else None
        mj.mj_forward(model, data)
        self.origin = data.body('torso_link').xpos.copy()
        # Scene inputs and planning are expressed in torso_link.
        model.geom('table').pos[:] += self.origin
        data.joint(model.njnt-1).qpos[:3] += self.origin
        self.address = [model.joint(name).qposadr.item() for name in JOINTS]
        data.qpos[self.address] = q
        data.joint('R_claw_joint').qpos[0] = -.95
        data.joint('R_hand_wide1_joint').qpos[0] = .95
        self.fixed = data.qpos.copy()
        self.held = model.joint('R_claw_joint').qposadr.item()
        self.dofs = model.joint('R_claw_joint').dofadr.item()
        # Prescribed axes must not fall freely during the contact solve.
        model.dof_armature[:self.dofs] += 1e4
        mj.mj_setConst(model, data)
        data.qpos[:] = self.fixed
        self.vel = [model.joint(name).dofadr.item() for name in JOINTS]
        self.advance(q, -.95, 350)

    def frame(self):
        if self.renderer is None:
            return
        self.renderer.update_scene(self.data, camera='view')
        image = self.renderer.render()[:, :, ::-1]
        self.writer.write(image)
        if self.viewer is not None and self.viewer.is_running():
            self.viewer.sync()

    def close(self):
        if self.writer is not None:
            self.writer.release()
            self.renderer.close()
        if self.viewer is not None:
            self.viewer.close()

    def center(self):
        return self.data.body('bottle').xpos - self.origin

    def contacts(self):
        names = set()
        for contact in self.data.contact:
            pair = {self.model.body(self.model.geom_bodyid[g]).name for g in contact.geom}
            if 'bottle' in pair:
                names.update(pair - {'bottle'})
        return names

    def advance(self, goal, opening, ticks):
        model, data = self.model, self.data
        start = self.fixed[self.address]
        for i in range(1, ticks + 1):
            t = i/ticks
            self.fixed[self.address] = start + t*t*(3-2*t)*(goal-start)
            data.qpos[:self.held] = self.fixed[:self.held]
            data.qvel[:self.dofs] = 0
            data.qvel[self.vel] = 6*t*(1-t)*(goal-start)/(ticks*model.opt.timestep)
            data.actuator('motor_R_claw_joint').ctrl[0] = opening
            mj.mj_step(model, data)
            for contact in data.contact:
                if model.geom('table').id in contact.geom:
                    ids = model.geom_bodyid[contact.geom]
                    if model.body('bottle').id not in ids:
                        raise ValueError('机械臂碰桌')
        mj.mj_forward(model, data)
        self.frame()


def observe(tcp, center, stamp, rng, head=False, missing=False):
    mount = None
    if head:
        camera = np.eye(4)
        camera[:3, 3] = [.16, -.10, .25]
        forward = np.array([.35, -.17, -.21])
        forward /= np.linalg.norm(forward)
        right = np.cross(forward, [0, 0, 1])
        right /= np.linalg.norm(right)
        camera[:3, :3] = np.column_stack((right, np.cross(forward, right), forward))
        mount = np.linalg.solve(tcp, camera)
    frame = render(tcp, center, DIAMETER, mount, 270 if head else 180)
    history = deque(maxlen=3)
    for _ in range(3):
        stamp += 135_000_000
        xyz = np.round(frame['xyz'] + rng.normal(0, .00035, frame['xyz'].shape), 3)
        if missing:
            xyz.fill(np.nan)
        _, report = analyze(dict(frame, xyz=xyz, stamp_ns=stamp), history)
    if 'error_mm' not in report:
        raise ValueError(report['status'])
    return stamp, report


def run(bias_deg, response, fault, video=None, viewer=False):
    geometry = Geometry()
    q = resolve_phase(load_plan(PACKAGE/'config/right_reach.yaml')[1], np.zeros(len(JOINTS)), geometry)
    bias = np.zeros_like(q)
    bias[JOINTS.index('right_elbow_joint')] = np.deg2rad(bias_deg)
    drive = q+bias
    scene = Scene(q, tcp_pose(geometry, q)[:3, 3] + [.116, -.014, .012], video, viewer)
    initial = scene.center()
    servo = BottleServo()
    rng = np.random.default_rng(42)
    trace = []
    result = dict(trace=trace, bias_deg=bias_deg, response=response, diameter_mm=DIAMETER)
    stamp = 0
    closed = False
    head = True
    handoff = False
    try:
        for index in range(65):
            tcp = tcp_pose(geometry, q)
            if head and index >= 8:
                raise ValueError('头部引导未收敛')
            stamp, report = observe(tcp, scene.center(), stamp, rng, head, fault == 'depth' and index == 6)
            error = tcp[:3,:3] @ report['error_mm']
            row = dict(phase='head' if head else servo.phase, error_mm=error.tolist(), stamp_ns=stamp)
            trace.append(row)
            if head:
                target = report['torso_mm']
                residual = error - [75, 0, 0]
                if np.max(abs(residual)) <= 2:
                    head = False
                    handoff = True
                    continue
                delta = np.clip(residual, -11, 11)
            else:
                if handoff and np.linalg.norm(report['torso_mm']-target) > 12:
                    raise ValueError('头腕目标不一致')
                handoff = False
                if closed and not FINGERS.issubset(scene.contacts()):
                    raise ValueError('双指接触丢失')
                # The simulator uses bilateral contact to infer the occupied width.
                # Stop short of the linkage behind the two pads.
                report['error_mm'] = report['error_mm'] - np.array([0., 0., 15.])
                delta = servo.update(stamp, report, tcp, DIAMETER if closed else 80., DIAMETER)
                row['phase'] = servo.phase
                if servo.phase == 'close':
                    scene.advance(q, -.95 if fault == 'empty' else 0., 500)
                    closed = True
                    continue
                if servo.phase == 'done':
                    scene.advance(q, 0., 500)
                    contacts = scene.contacts()
                    rise = (scene.center()[2]-initial[2])*1000
                    result.update(lift_mm=float(rise), contacts=sorted(contacts))
                    if rise < 16 or not FINGERS.issubset(contacts) or 'world' in contacts:
                        raise ValueError('保持阶段抓取失败')
                    result['phase'] = 'done'
                    return result
            row['step_mm'] = delta.tolist()
            goal = geometry.translate(q, 1, delta/1000, drive-q)
            drive += goal-q
            if np.any(drive[RIGHT] < geometry.limits[RIGHT,0]) or np.any(drive[RIGHT] > geometry.limits[RIGHT,1]):
                raise ValueError('指令超出关节限位')
            if fault != 'stall':
                q += response*(drive-bias-q)
            opening = 0. if closed and fault != 'slip' else -.95
            scene.advance(q, opening, 180)
        raise ValueError('超出观测轮数')
    except ValueError as exc:
        result.update(phase='stopped', reason=str(exc), contacts=sorted(scene.contacts()))
        scene.close()
        return result
