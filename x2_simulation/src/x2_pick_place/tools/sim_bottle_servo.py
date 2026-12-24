"""离线右腕 RGB-D 圆柱瓶闭环演练。仅计算运动学，不连接机器人。"""
import argparse
from collections import deque
import json
from pathlib import Path
import sys

import numpy as np

from bottle_servo import BottleServo
from wrist_bottle import CAMERAS, analyze, nominal_tcp

PACKAGE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(PACKAGE))
from x2_pick_place.fixed_grasp import load_plan, resolve_phase
from x2_pick_place.table_pose import Geometry, JOINTS, SLICES

RIGHT = SLICES[1]
DIAMETER = 60.


def tcp_pose(geometry, q):
    p, r = geometry.pose(q, 1)
    pose = np.eye(4)
    pose[:3, :3] = r
    pose[:3, 3] = p + .135 * r[:, 2]
    return pose


def render(tcp, bottle, diameter=DIAMETER, mount=None, focal=180):
    # Intersect pinhole rays with the front wall of an upright cylinder.
    if mount is None:
        mount = nominal_tcp()
    camera = tcp @ mount
    row, col = np.indices((240, 320))
    rays = np.stack(((col - 160) / focal, (row - 120) / focal, np.ones_like(col)), axis=2)
    directions = rays @ camera[:3, :3].T
    relative = camera[:3, 3] - bottle
    a = np.sum(directions[:, :, :2] ** 2, axis=2)
    b = directions[:, :, :2] @ relative[:2]
    c = relative[:2] @ relative[:2] - (diameter / 2000) ** 2
    disc = b * b - a * c
    depth = (-b - np.sqrt(disc.clip(0))) / np.maximum(a, 1e-10)
    height = relative[2] + depth * directions[:, :, 2]
    wall = (disc >= 0) & (depth > 0) & (abs(height) <= .1)
    image = np.zeros(rays.shape, np.uint8)
    image[wall & (abs(height - .02) <= .006)] = [190, 90, 25]
    xyz = rays * np.where(wall, depth, .65)[:, :, None]
    return dict(image=image, xyz=xyz, k=[focal, 0, 160, 0, focal, 120, 0, 0, 1],
                serial=CAMERAS['right'], tcp_from_optical=mount, torso_from_tcp=tcp,
                diameter_mm=diameter, down_mm=20., skew_ms=1., age_ms=50.)


def simulate(bias_deg, axis=None, fault=None, response=1.):
    geometry = Geometry()
    plan = load_plan(PACKAGE / 'config/right_reach.yaml')
    measured = resolve_phase(plan[1], np.zeros(len(JOINTS)), geometry)
    # Model a static elbow discrepancy in the actuator, with a known starting readback.
    bias = np.zeros_like(measured)
    bias[JOINTS.index('right_elbow_joint')] = np.deg2rad(bias_deg)
    command = measured + bias
    if np.any(command[RIGHT] < geometry.limits[RIGHT, 0]) or np.any(command[RIGHT] > geometry.limits[RIGHT, 1]):
        raise ValueError('初始目标超出 URDF 关节范围')
    initial = tcp_pose(geometry, measured)
    bottle = initial[:3, 3] + [.07, -.014, .012]
    gap = 80.
    servo = BottleServo(axis)
    trace = []
    rng = np.random.default_rng(42)
    stamp = 0
    result = dict(bias_deg=bias_deg, response=response, fault=fault, trace=trace)
    try:
        for index in range(60):
            tcp = tcp_pose(geometry, measured)
            frame = render(tcp, bottle)
            history = deque(maxlen=3)
            for _ in range(3):
                stamp += 100_000_000
                xyz = np.round(frame['xyz'] + rng.normal(0, .0002, frame['xyz'].shape), 3)
                if fault == 'depth' and index == 2:
                    xyz.fill(np.nan)
                _, report = analyze(dict(frame, stamp_ns=stamp, xyz=xyz), history)
            row = dict(stamp_ns=stamp, measured_deg=np.degrees(measured[RIGHT]).tolist(),
                       command_deg=np.degrees(command[RIGHT]).tolist(), gap_mm=gap,
                       tcp_mm=(tcp[:3, 3] * 1000).tolist(), status=report['status'])
            trace.append(row)
            if 'error_mm' in report:
                row['error_mm'] = (tcp[:3, :3] @ report['error_mm']).tolist()
            delta = servo.update(stamp, report, tcp, gap, DIAMETER)
            row['phase'] = servo.phase
            if servo.phase in ('aligned', 'done'):
                result['phase'] = servo.phase
                if servo.phase == 'done':
                    result['lift_mm'] = float(tcp[2, 3] * 1000 - servo.lift_start[0][2])
                return result
            if servo.phase == 'close':
                result['actual_close_error_mm'] = ((bottle - tcp[:3, 3]) * 1000).tolist()
                gap = 0. if fault == 'empty' else DIAMETER
                continue
            row['step_mm'] = delta.tolist()
            goal = geometry.translate(measured, 1, delta / 1000, command - measured)
            command = command + (goal - measured)
            if fault != 'stall':
                measured += response * (command - bias - measured)
            if servo.phase == 'lift' and fault != 'slip':
                bottle += tcp_pose(geometry, measured)[:3, 3] - tcp[:3, 3]
        raise ValueError('超出最大观测轮数')
    except ValueError as exc:
        result.update(phase='stopped', reason=str(exc))
        return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bias-deg', type=float, default=-10.)
    parser.add_argument('--response', type=float, default=1., help='每步达到稳态位移的比例 (0, 1]')
    parser.add_argument('--axis', choices=['x', 'y', 'z'])
    parser.add_argument('--fault', choices=['depth', 'stall', 'empty', 'slip'])
    parser.add_argument('--out', type=Path)
    parser.add_argument('--physics', action='store_true', help='头腕联合定位和 MuJoCo 接触验证')
    parser.add_argument('--video', type=Path, help='物理仿真保存 MP4 视频')
    parser.add_argument('--viewer', action='store_true', help='打开 MuJoCo 3D 窗口')
    args = parser.parse_args()
    if args.physics and args.axis:
        parser.error('物理验证需要完整流程')
    if not np.isfinite(args.bias_deg):
        parser.error('偏差必须是有限角度')
    if not 0 < args.response <= 1:
        parser.error('响应比例需在 (0, 1] 内')
    try:
        if args.physics:
            from sim_bottle_physics import run
            result = run(args.bias_deg, args.response, args.fault, args.video, args.viewer)
        else:
            result = simulate(args.bias_deg, 'xyz'.index(args.axis) if args.axis else None, args.fault, args.response)
    except ValueError as exc:
        parser.error(str(exc))
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        with args.out.open('x') as output:
            json.dump(result, output, indent=2, allow_nan=False)
    for row in result.pop('trace'):
        print(row.get('phase', 'stopped'), np.round(row.get('error_mm', []), 2), row.get('step_mm', []))
    print(result)
    return int(result['phase'] == 'stopped')


if __name__ == '__main__':
    sys.exit(main())
