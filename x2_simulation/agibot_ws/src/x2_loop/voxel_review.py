"""Offline OctoMap comparison for x2_loop. No ROS nodes or motion interfaces."""
import argparse
import csv
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
from tempfile import TemporaryDirectory

os.environ.update(OPENBLAS_NUM_THREADS="1", OMP_NUM_THREADS="2")
import cv2
import numpy as np
import open3d as o3d
import yaml
from scipy.spatial import cKDTree
from scipy.spatial.transform import Rotation
from x2_loop import MAPS, HERE, read_frames
from backend import transform


def floor_plane(path, positions):
    points = np.asarray(o3d.io.read_point_cloud(str(path)).points)
    near = cKDTree(positions[:, :2]).query(points[:, :2])[0] < 3
    candidates = points[near & (points[:, 2] > -1.5) & (points[:, 2] < -.45)]
    if len(candidates) < 1000:
        raise ValueError("地面候选点不足")
    rng = np.random.default_rng(5)
    sample = candidates[rng.choice(len(candidates), min(7000, len(candidates)), replace=False)]
    best = 0
    for _ in range(1800):
        a, b, c = sample[rng.choice(len(sample), 3, replace=False)]
        n = np.cross(b-a, c-a)
        if abs(n[2]) < 1e-10 or abs(n[2]) < .97*np.linalg.norm(n):
            continue
        n /= np.copysign(np.linalg.norm(n), n[2])
        count = np.count_nonzero(np.abs((sample-a) @ n) < .065)
        if count > best:
            best, normal, d = count, n, -a@n
    if best < .25*len(sample):
        raise ValueError("未找到稳定的近水平地面")
    for _ in range(3):
        support = candidates[np.abs(candidates@normal+d) < .065]
        center = support.mean(axis=0)
        normal = np.linalg.svd(support-center, full_matrices=False)[2][-1]
        if normal[2] < 0:
            normal *= -1
        d = -center@normal
    if normal[2] < .97 or len(support) < len(candidates)*.25:
        raise ValueError("地面拟合失败")
    return dict(normal=normal.tolist(), offset=float(d), support=len(support),
                candidates=len(candidates), median_sensor_height=float(np.median(positions@normal+d)))


def trajectory(path, times):
    with path.open() as stream:
        rows = list(csv.DictReader(stream))
    if [int(r["stamp_ns"]) for r in rows] != times.tolist():
        raise ValueError("轨迹与录包时间戳不一致")
    values = np.array([[float(r[k]) for k in "x y z qx qy qz qw".split()] for r in rows])
    if not np.isfinite(values).all():
        raise ValueError("轨迹包含非有限值")
    poses = np.tile(np.eye(4), (len(times), 1, 1))
    poses[:, :3, :3] = Rotation.from_quat(values[:, 3:]).as_matrix()
    poses[:, :3, 3] = values[:, :3]
    return poses


def project(binary, bounds, poses, scans, low, high, radius, plane=None):
    def height(points):
        if plane:
            points[..., 2] = points @ plane["normal"] + plane["offset"]
        return points

    args = [*bounds, low, high, -1 if plane else radius, len(scans)]
    with subprocess.Popen([str(binary), *map(str, args)], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE) as proc:
        for i, (pose, scan) in enumerate(zip(poses, scans), 1):
            world = transform(scan, pose)
            origin = pose[:3, 3].copy()
            if plane:
                # Preserve physical range before replacing Z with signed floor distance.
                world = world[np.linalg.norm(world-origin, axis=1) <= radius]
            proc.stdin.write(struct.pack("<I3f", len(world), *height(origin)))
            proc.stdin.write(height(world).astype("<f4").tobytes())
            if i % 100 == 0 or i == len(scans):
                print("离地高度" if plane else "固定 Z", f"{i}/{len(scans)}", flush=True)
        raw, _ = proc.communicate()
        if proc.returncode:
            raise RuntimeError(f"OctoMap failed {proc.returncode}")
    return np.frombuffer(raw, np.uint8).reshape(bounds[3], bounds[2])[::-1].copy()


def save(path, data):
    if not cv2.imwrite(str(path), data):
        raise OSError(path)


def compare(old, new):
    codes = {"occupied": 0, "unknown": 205, "free": 254}
    return {f"{a}_to_{b}": int(np.sum((old == i) & (new == j)))
            for a, i in codes.items() for b, j in codes.items()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference")
    parser.add_argument("-o", "--output", required=True)
    parser.add_argument("--low", type=float, default=.13)
    parser.add_argument("--high", type=float, default=1.5)
    args = parser.parse_args()
    if not all(re.fullmatch(r"[\w][\w.-]*", x) for x in (args.reference, args.output)):
        parser.error("使用 maps 下的目录名")
    if not 0 < args.low < args.high < 4:
        parser.error("检查离地高度范围")
    ref, target = MAPS/args.reference, MAPS/args.output
    if target.exists():
        raise FileExistsError(target)
    source = json.loads((ref/"processing.json").read_text())
    meta = yaml.safe_load((ref/"projected_map.yaml").read_text())
    old = cv2.imread(str(ref/"projected_map.pgm"), 0)
    if meta["resolution"] != .05 or meta["origin"][2] or not np.isin(old, [0,205,254]).all():
        raise ValueError("仅支持 x2_loop 的 5 cm 无旋转三值地图")
    bounds = [round(x*20) for x in meta["origin"][:2]] + list(old.shape[::-1])
    report = dict(reference=args.reference, source=source["source"], range=source["range"],
                  low=args.low, high=args.high, operation="offline_voxel_review")
    with TemporaryDirectory(dir=MAPS, prefix=".review-") as tmp:
        work = Path(tmp)
        binary = work/"voxel"
        subprocess.run(["g++", "-O3", "-std=c++17", str(HERE/"voxel_review.cpp"),
                        "-loctomap", "-loctomath", "-o", str(binary)], check=True)
        times, _, scans = read_frames(Path(source["source"]), report)
        poses = trajectory(ref/"trajectory.csv", times)
        plane = floor_plane(ref/"map_merged.pcd", poses[:, :3, 3])
        print("拟合地面", plane, flush=True)
        report["floor"] = plane
        panels = []
        for name, low, high, floor in [("fixed", source["low"], source["high"], None),
                                        ("floor", args.low, args.high, plane)]:
            grid = project(binary, bounds, poses, scans, low, high, source["range"], floor)
            stats = dict(low=low, high=high, raw=compare(old, grid))
            grid[(grid == 254) & (old != 254)] = 205
            stats["published"] = compare(old, grid)
            report[name] = stats
            print(name, stats, flush=True)
            if not (grid == 0).any() or not (grid == 254).any():
                raise ValueError("投影缺少障碍或空闲格")
            save(work/(name+".png"), grid)
            panels.append(grid)
        binary.unlink()
        save(work/"projected_map.pgm", grid)
        save(work/"preview.png", grid)
        for file in ("projected_map.yaml", "trajectory.csv", "map_merged.pcd"):
            shutil.copyfile(ref/file, work/file)
        diff = cv2.cvtColor(old, cv2.COLOR_GRAY2BGR)
        diff[(old == 0) & (grid == 205)] = (255,125,0)
        diff[(old != 0) & (grid == 0)] = (0,45,240)
        diff[(old == 254) & (grid == 205)] = (0,175,245)
        save(work/"changes.png", diff)
        views = []
        for title, img in zip(["Reference", "Voxel / fixed Z", "Voxel / floor", "Changes"],
                              [old, *panels, diff]):
            if img.ndim == 2:
                img = cv2.cvtColor(img, cv2.COLOR_GRAY2BGR)
            view = cv2.copyMakeBorder(img, 32, 4, 4, 4, cv2.BORDER_CONSTANT, value=(50,45,40))
            cv2.putText(view, title, (10,22), cv2.FONT_HERSHEY_SIMPLEX, .6, (255,255,255), 1, cv2.LINE_AA)
            views.append(view)
        save(work/"comparison.png", np.vstack([np.hstack(views[:2]),np.hstack(views[2:])]))
        (work/"processing.json").write_text(json.dumps(report, indent=2))
        work.chmod(0o755)
        if target.exists():
            raise FileExistsError(target)
        work.rename(target)
        print(target/"comparison.png")


if __name__ == "__main__":
    main()
