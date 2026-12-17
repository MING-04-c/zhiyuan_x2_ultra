"""Offline floor-relative 3D occupancy and temporal comparisons for x2_loop."""
import argparse
import json
import re
import shutil
import struct
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from voxel_review import MAPS, HERE, read_frames, trajectory, floor_plane, transform, save, compare
import cv2
import numpy as np
import yaml


def accumulate(work, ref, source, old, meta, low, high, report):
    binary = work / "evidence"
    subprocess.run(["g++", "-std=c++17", "-O3", str(HERE/"evidence.cpp"),
                    "-loctomap", "-loctomath", "-o", str(binary)], check=True)
    times, _, scans = read_frames(Path(source["source"]), report)
    poses = trajectory(ref/"trajectory.csv", times)
    plane = floor_plane(ref/"map_merged.pcd", poses[:, :3, 3])
    report["plane"] = plane
    elapsed = (times-times[0])/1e9
    layers = int(np.floor(high*20))+1
    x, y = np.rint(np.array(meta["origin"][:2])*20).astype(int)
    args = [x, y, old.shape[1], old.shape[0], low, high, len(times), elapsed[-1], layers]
    output = work/"evidence.bin"
    with output.open("wb") as stream, subprocess.Popen(
            [str(binary), *map(str,args)], stdin=subprocess.PIPE, stdout=stream) as proc:
        for i, (t, pose, scan) in enumerate(zip(elapsed, poses, scans), 1):
            world = transform(scan[np.linalg.norm(scan,axis=1)<=source["range"]], pose)
            origin = pose[:3,3].copy()
            for points in (origin, world):
                points[...,2] = points @ plane["normal"] + plane["offset"]
            proc.stdin.write(struct.pack("<I4f", len(world), t, *origin))
            proc.stdin.write(world.astype("<f4").tobytes())
            if i % 300 == 0:
                print(f"三维射线 {i}/{len(times)}", flush=True)
        proc.stdin.close()
        if proc.wait():
            raise RuntimeError(f"三维射线计算失败 {proc.returncode}")
    binary.unlink()
    return layers


def evidence(path, shape, layers):
    dtype = np.dtype([("hits","<u4",3),("misses","<u4",3),("first","<f4"),("last","<f4")])
    return np.memmap(path, dtype=dtype, mode="r", shape=(*shape,layers))


def project(data, old):
    from scipy.ndimage import maximum_filter1d, minimum_filter1d

    hits = data["hits"].sum(axis=3, dtype=np.uint32)
    misses = data["misses"].sum(axis=3, dtype=np.uint32)
    # Beta(1,1) posterior mean of a return given that a ray reached this voxel.
    probability = (hits + 1.) / (hits + misses + 2.)
    duration = data["last"] - data["first"]
    stable = (hits >= 3) & (duration >= .5) & (probability >= .50)
    # A weaker return needs a vertical run or support on opposite sides.
    weak = (hits >= 2) & (probability >= .30)
    vertical = minimum_filter1d(weak, 3, axis=2, mode="constant")
    nearby = maximum_filter1d(weak, 3, axis=2, mode="constant")
    padded = np.pad(nearby, ((1,1),(1,1),(0,0)))
    h, w = old.shape
    line = np.zeros_like(weak)
    for dy, dx in [(1,0),(0,1),(1,1),(1,-1)]:
        left = padded[1-dy:1-dy+h,1-dx:1-dx+w]
        right = padded[1+dy:1+dy+h,1+dx:1+dx+w]
        line |= left & right
    supported = weak & (vertical | line) & (duration >= .2)
    occupied = (stable | supported).any(axis=2)
    grid = np.full_like(old, 205)
    # Only confirm existing free space. Never clear an old obstacle or unknown.
    clear = (misses >= 3) & (probability <= .25)
    grid[(old == 254) & clear.any(axis=2) & ~weak.any(axis=2)] = 254
    grid[occupied] = 0
    stats = dict(stable_columns=int(stable.any(axis=2).sum()),
                 extra_structure=int((occupied & ~stable.any(axis=2)).sum()),
                 transitions=compare(old,grid))
    return grid, stats


def periods(data, grid, work):
    # Compare only locations observed in both periods. Missing coverage is unknown.
    from scipy.ndimage import distance_transform_edt

    observed = []
    occupied = []
    panels = []
    for i in range(3):
        hits = data["hits"][...,i]
        misses = data["misses"][...,i]
        mask = ((hits >= 2) & (hits >= misses)).any(axis=2)
        seen = ((hits + misses) >= 2).any(axis=2)
        occupied.append(mask)
        observed.append(seen)
        view = np.full_like(grid,205)
        view[seen] = 254
        view[mask] = 0
        panels.append(view)
    save(work/"periods.png", np.hstack(panels))
    stats = []
    for a,b in [(0,1),(1,2),(0,2)]:
        joint = observed[a] & observed[b]
        distances = []
        for src,dst in [(a,b),(b,a)]:
            if occupied[dst].any():
                distances.extend(distance_transform_edt(~occupied[dst])[occupied[src] & joint])
        if distances:
            stats.append(dict(periods=[a+1,b+1], samples=len(distances),
                              within_10cm=float(np.mean(np.array(distances)<=2)),
                              p90_m=float(np.percentile(distances,90)*.05)))
    return stats


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference",help="x2_loop 的 -loop 或 -frames 地图名")
    parser.add_argument("-o","--output",required=True)
    parser.add_argument("--low",type=float,default=.13)
    parser.add_argument("--high",type=float,default=1.50)
    args = parser.parse_args()
    if not all(re.fullmatch(r"[\w][\w.-]*",s) for s in (args.reference,args.output)):
        parser.error("请输入 maps 下的地图名")
    if not 0 <= args.low < args.high <= 4:
        parser.error("请检查离地高度范围")
    ref, target = MAPS/args.reference, MAPS/args.output
    if target.exists():
        raise FileExistsError(target)
    source = json.loads((ref/"processing.json").read_text())
    meta = yaml.safe_load((ref/"projected_map.yaml").read_text())
    old = cv2.imread(str(ref/"projected_map.pgm"),0)
    if (source["operation"] not in ("frame_rays","kiss_gtsam") or old is None
            or meta["resolution"] != .05 or meta["origin"][2] != 0
            or not np.isin(old,[0,205,254]).all()):
        parser.error("需要 x2_loop 生成的 5 cm 三值地图")
    report = dict(operation="floor_occupancy", reference=ref.name, source=source["source"],
                  low=args.low, high=args.high, range=source["range"])
    with TemporaryDirectory(dir=MAPS, prefix=".occupancy-") as tmp:
        work = Path(tmp)
        layers = accumulate(work,ref,source,old,meta,args.low,args.high,report)
        raw = work/"evidence.bin"
        data = evidence(raw,old.shape,layers)
        grid,stats = project(data,old)
        report.update(stats)
        report["time_comparison"] = periods(data,grid,work)
        del data
        raw.unlink()
        if not (grid==0).any() or not (grid==254).any():
            raise ValueError("缺少障碍或空闲区域，请检查参数")
        save(work/"projected_map.pgm",grid)
        save(work/"preview.png",grid)
        save(work/"comparison.png",np.hstack([old,np.full((len(old),6),110,np.uint8),grid]))
        for name in ("projected_map.yaml","trajectory.csv","map_merged.pcd"):
            shutil.copyfile(ref/name,work/name)
        (work/"processing.json").write_text(json.dumps(report,indent=2))
        work.chmod(0o755)
        if target.exists():
            raise FileExistsError(target)
        work.rename(target)
    print(target,report,flush=True)


if __name__ == "__main__":
    main()
