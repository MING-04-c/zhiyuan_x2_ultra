#!/usr/bin/env python3
"""Compute gripper reference frames from the X2 OmniPicker URDF.

This reports only URDF-defined geometry.  It cannot infer a wrist-camera
origin because the URDF contains no camera link or camera mount joint.
"""
from __future__ import annotations

import argparse
import json
import math
import xml.etree.ElementTree as ET
from pathlib import Path

import numpy as np


def rotation_xyz(rpy: np.ndarray) -> np.ndarray:
    roll, pitch, yaw = rpy
    cr, sr = math.cos(roll), math.sin(roll)
    cp, sp = math.cos(pitch), math.sin(pitch)
    cy, sy = math.cos(yaw), math.sin(yaw)
    return np.array(
        [
            [cy * cp, cy * sp * sr - sy * cr, cy * sp * cr + sy * sr],
            [sy * cp, sy * sp * sr + cy * cr, sy * sp * cr - cy * sr],
            [-sp, cp * sr, cp * cr],
        ],
        dtype=float,
    )


def origin_transform(element: ET.Element) -> np.ndarray:
    origin = element.find("origin")
    xyz = np.fromstring(origin.get("xyz", "0 0 0"), sep=" ") if origin is not None else np.zeros(3)
    rpy = np.fromstring(origin.get("rpy", "0 0 0"), sep=" ") if origin is not None else np.zeros(3)
    transform = np.eye(4)
    transform[:3, :3] = rotation_xyz(rpy)
    transform[:3, 3] = xyz
    return transform


def load_joints(path: Path):
    root = ET.parse(path).getroot()
    joints = {}
    for joint in root.findall("joint"):
        parent = joint.find("parent")
        child = joint.find("child")
        if parent is None or child is None:
            continue
        axis = joint.find("axis")
        joints[child.get("link")] = {
            "parent": parent.get("link"),
            "name": joint.get("name"),
            "type": joint.get("type"),
            "axis": axis.get("xyz") if axis is not None else None,
            "transform": origin_transform(joint),
        }
    return joints


def transform_to(joints, ancestor: str, child: str) -> np.ndarray:
    result = np.eye(4)
    current = child
    while current != ancestor:
        joint = joints[current]
        result = joint["transform"] @ result
        current = joint["parent"]
    return result


def vec(values):
    return [round(float(v), 9) for v in np.asarray(values)]


def report(path: Path, side: str):
    side = side.lower()
    prefix = "R" if side == "right" else "L"
    wrist = f"{side}_wrist_roll_link"
    base = f"{prefix}_omnipicker_base_link"
    joints = load_joints(path)
    base_from_wrist = transform_to(joints, wrist, base)

    if side == "right":
        narrow = "R_hand_narrow1_Link"
        wide = "R_hand_wide1_Link"
    else:
        narrow = "L_hand_narrow1_Link"
        wide = "L_hand_wide1_Link"

    wrist_from_narrow = transform_to(joints, wrist, narrow)
    wrist_from_wide = transform_to(joints, wrist, wide)
    narrow_root = wrist_from_narrow[:3, 3]
    wide_root = wrist_from_wide[:3, 3]
    pinch_center = (narrow_root + wide_root) / 2.0
    closing_axis = wide_root - narrow_root
    closing_axis /= np.linalg.norm(closing_axis)

    # The URDF base frame is the gripper reference frame. Its columns are the
    # local +X, +Y, +Z axes expressed in wrist_roll coordinates.
    axes = base_from_wrist[:3, :3]
    return {
        "urdf": str(path),
        "side": side,
        "units": "m",
        "camera_in_urdf": False,
        "wrist_roll_to_gripper_base": {
            "translation": vec(base_from_wrist[:3, 3]),
            "rotation_columns": [vec(axes[:, i]) for i in range(3)],
            "rpy_source": "R_omnipicker_joint origin rpy=3.14 0 0",
        },
        "gripper_reference": {
            "origin": "R_omnipicker_base_link",
            "x_axis_in_wrist_roll": vec(axes[:, 0]),
            "y_axis_in_wrist_roll": vec(axes[:, 1]),
            "z_axis_in_wrist_roll": vec(axes[:, 2]),
        },
        "finger_roots_at_joint_zero": {
            "narrow": vec(narrow_root),
            "wide": vec(wide_root),
            "pinch_center": vec(pinch_center),
            "closing_axis_narrow_to_wide": vec(closing_axis),
            "opening_width": round(float(np.linalg.norm(wide_root - narrow_root)), 9),
        },
        "links": {
            "narrow_root": narrow,
            "wide_root": wide,
            "base": base,
        },
        "note": "The URDF defines the gripper, not the D405/wrist camera. Camera origin and optical axes still require a camera TF or hand-eye/measurement calibration.",
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--urdf", type=Path, default=Path(__file__).parents[3].resolve() / "sim_mujoco/configuration/robot/x2_urdf_v1.4/X2-Ultra_omnipicker.urdf")
    parser.add_argument("--side", choices=("left", "right"), default="right")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    result = report(args.urdf, args.side)
    if args.json:
        print(json.dumps(result, ensure_ascii=False, indent=2))
        return
    base = result["wrist_roll_to_gripper_base"]
    fingers = result["finger_roots_at_joint_zero"]
    print(f"URDF: {result['urdf']}")
    print(f"side: {result['side']}")
    print("wrist_roll -> gripper_base translation [m]:", base["translation"])
    print("gripper +X,+Y,+Z in wrist_roll:", result["gripper_reference"]["x_axis_in_wrist_roll"], result["gripper_reference"]["y_axis_in_wrist_roll"], result["gripper_reference"]["z_axis_in_wrist_roll"])
    print("narrow root [m]:", fingers["narrow"])
    print("wide root [m]:", fingers["wide"])
    print("pinch center [m]:", fingers["pinch_center"])
    print("closing axis narrow -> wide:", fingers["closing_axis_narrow_to_wide"])
    print("opening width at joint zero [m]:", fingers["opening_width"])
    print(result["note"])


if __name__ == "__main__":
    main()
