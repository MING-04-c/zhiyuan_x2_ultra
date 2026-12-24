"""Offline replay of snack_stereo_recheck.npz. Pixel and tabletop ROIs are frame-specific."""
import json
import xml.etree.ElementTree as ET
from pathlib import Path

import numpy as np
from scipy.optimize import least_squares
from scipy.spatial.transform import Rotation

from x2_pick_place.table_pose import Geometry, SLICES, URDF, JOINTS


def hand_mesh(angle):
    """Transform all right finger and base visual vertices using the URDF mimic joints."""
    robot = ET.parse(URDF)
    transforms = {"R_omnipicker_base_link": (np.zeros(3), np.eye(3))}
    angles = {"R_claw_joint": angle}

    def compose(parent, element):
        pos, rot = parent
        origin = element.find("origin")
        if origin is None:
            return pos, rot
        xyz = np.fromstring(origin.get("xyz", "0 0 0"), sep=" ")
        rpy = np.fromstring(origin.get("rpy", "0 0 0"), sep=" ")
        return pos + rot @ xyz, rot @ Rotation.from_euler("xyz", rpy).as_matrix()

    for joint in robot.findall("joint"):
        parent = joint.find("parent").get("link")
        if parent not in transforms:
            continue
        pos, rot = compose(transforms[parent], joint)
        mimic = joint.find("mimic")
        if mimic is not None:
            angles[joint.get("name")] = (angles[mimic.get("joint")] *
                                         float(mimic.get("multiplier", 1)) + float(mimic.get("offset", 0)))
        if joint.get("type") != "fixed":
            axis = np.fromstring(joint.find("axis").get("xyz"), sep=" ")
            rot = rot @ Rotation.from_rotvec(axis * angles[joint.get("name")]).as_matrix()
        transforms[joint.find("child").get("link")] = pos, rot
    parts = {}
    for name, transform in transforms.items():
        visual = robot.find(f"link[@name='{name}']/visual")
        if visual is None:
            continue
        pos, rot = compose(transform, visual)
        mesh = visual.find("geometry/mesh")
        path = URDF.parent / mesh.get("filename")
        triangles = np.fromfile(path, dtype="12u1, (3,3)<f4, <u2", offset=84)
        vertices = triangles["f1"].reshape(-1, 3)
        parts[name] = vertices @ rot.T + pos
    return parts


def table(frame, u, v):
    # Bare tabletop left and right of the bag in this rectified image.
    y, x = np.indices(frame["depth_m"].shape)
    roi = ((x > 535) & (x < 685) & (y > 565) & (y < 689))
    roi |= ((x > 825) & (x < 855) & (y > 630) & (y < 678))
    depth = frame["depth_m"]
    k = frame["K"]
    transform = frame["torso_from_camera"]
    def points(mask):
        z = depth[mask]
        rays = np.column_stack((x[mask], y[mask], np.ones(len(z)))) @ np.linalg.inv(k).T
        return (rays * z[:, None]) @ transform[:3, :3].T + transform[:3, 3]

    valid = np.isfinite(depth) & (depth > .2) & (depth < .9)
    cloud = points(roi & valid)
    design = np.column_stack((cloud[:, :2], np.ones(len(cloud))))
    coef = least_squares(lambda c: design @ c - cloud[:, 2], [0, 0, .15],
                         loss="soft_l1", f_scale=.005).x
    normal = np.r_[-coef[:2], 1.]
    scale = np.linalg.norm(normal)
    normal /= scale
    offset = coef[2] / scale
    patch = points(valid & (abs(x-u) <= 3) & (abs(y-v) <= 3))
    target = points((x == u) & (y == v))[0]
    print("plane", normal, offset, len(cloud), "abs residual mm p50,p90",
          np.percentile(abs(cloud @ normal - offset), [50, 90])*1000)
    print("target mm", target*1000, "height mm", (target @ normal-offset)*1000,
          "patch", len(patch), np.median(patch, axis=0)*1000)
    return normal, offset, target


def audit(geometry, target, direction, roll, reach, seed, mesh, normal, offset):
    direction = direction / np.linalg.norm(direction)
    up = np.array([0., 0., 1.])
    axis = up - direction * direction[2]
    axis /= np.linalg.norm(axis)
    x = Rotation.from_rotvec(direction*np.radians(roll)).apply(axis)
    desired = np.column_stack((x, np.cross(direction, x), direction))
    arm = SLICES[1]
    low, high = geometry.limits[arm].T
    q = np.zeros(len(JOINTS))
    previous = np.clip(np.radians(seed), low, high)
    rows = []
    for distance in np.linspace(.070, 0., 15):
        goal = target - direction * (reach + distance)

        def error(angles):
            q[arm] = angles
            pos, rot = geometry.pose(q, 1)
            return np.r_[pos-goal, .16*Rotation.from_matrix(desired.T @ rot).as_rotvec(),
                         .001*(angles-previous), .001*np.exp(-np.minimum(angles-low, high-angles)/.06)]

        result = least_squares(error, previous, bounds=(low, high), max_nfev=150)
        previous = result.x
        q[arm] = previous
        pos, rot = geometry.pose(q, 1)
        margin = np.degrees(np.minimum(previous-low, high-previous))
        rows.append(dict(remaining_mm=round(distance*1000), angles_deg=np.degrees(previous).tolist(),
                         tcp_error_mm=float(np.linalg.norm(pos+reach*rot[:, 2]-target+distance*direction)*1000),
                         angle_error_deg=float(np.degrees(Rotation.from_matrix(desired.T@rot).magnitude())),
                         margin_deg=float(margin.min()), limiting_joint=JOINTS[arm][margin.argmin()],
                         plane_gap_mm=float((np.min(mesh @ (rot.T @ normal))+pos @ normal-offset)*1000)))
    return rows


def main():
    root = Path(__file__).resolve().parents[3] / "log"
    frame = np.load(root/"snack_stereo_recheck.npz")
    if int(frame["rgb_ns"]) != 1798020983303288089:
        raise ValueError("重新选取与该帧匹配的桌面区域和目标像素")
    normal, offset, target = table(frame, 733, 678)
    geometry = Geometry()
    from scipy.spatial import ConvexHull
    models = []
    claw_angles = np.linspace(0, -1, 21)
    for angle in claw_angles:
        parts = hand_mesh(angle)
        vertices = np.vstack(list(parts.values()))
        models.append(vertices[ConvexHull(vertices).vertices])
    mesh = np.vstack(models)
    seed = [-21.1031, -7.7291, 6.2300, -76.999, -145.746, 25.413, 4.594]
    direction = np.array([.826288725, .394482099, .402033353])
    report = dict(frame_ns=int(frame["rgb_ns"]), pixel=[733,678], target_m=target.tolist(),
                  plane_normal=normal.tolist(), plane_offset_m=offset,
                  claw_angles_rad=claw_angles.tolist(), paths=[])
    trials = [(direction, 120, .0934, seed)]
    # sim_pick.py uses a nominal 140 mm tool centre. Sweep tilt and roll for this frame.
    for tilt in (0, 5, 10):
        for roll in (0, 10, 15, 20, 25, 30):
            trials.append(([1., .30, np.tan(np.radians(tilt))], roll, .140,
                           [-25, -15, 15, -90, -roll, 10, 25]))
    for vector, roll, reach, start in trials:
        rows = audit(geometry, target, vector, roll, reach, start, mesh, normal, offset)
        angles = np.array([row["angles_deg"] for row in rows])
        path = dict(approach=(vector / np.linalg.norm(vector)).tolist(), roll_deg=roll,
                    tcp_mm=reach*1000, max_step_deg=float(abs(np.diff(angles,axis=0)).max()),
                    max_error_mm=max(row["tcp_error_mm"] for row in rows),
                    max_angle_deg=max(row["angle_error_deg"] for row in rows),
                    min_margin_deg=min(row["margin_deg"] for row in rows),
                    min_gap_mm=min(row["plane_gap_mm"] for row in rows), samples=rows)
        report["paths"].append(path)
    for index, path in enumerate(report["paths"]):
        print(index, path["roll_deg"], np.round([path[key] for key in (
            "max_step_deg", "max_error_mm", "max_angle_deg", "min_margin_deg", "min_gap_mm")], 4))
    (root/"snack_path_audit.json").write_text(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
