"""Recover repeated structure in an existing floor-based voxel review."""
import os
os.environ.update(OPENBLAS_NUM_THREADS="1", OMP_NUM_THREADS="2")
import argparse
import json
import re
import shutil
from tempfile import TemporaryDirectory
from pathlib import Path

import cv2
import numpy as np
import yaml
from scipy import ndimage
from voxel_review import MAPS, read_frames, trajectory, transform, floor_plane, compare, save


def count_frames(scans, poses, shape, origin, plane, low, high, radius):
    # Arrays indexed by height, image row, image column.
    nz = int(np.ceil(high*20))
    height, width = shape
    hits = np.zeros((nz, height, width), np.uint32)
    columns = np.zeros(shape, np.uint32)
    x0, y0 = np.rint(np.array(origin[:2])*20).astype(int)
    for i, (scan, pose) in enumerate(zip(scans, poses), 1):
        world = transform(scan[np.linalg.norm(scan, axis=1) <= radius], pose)
        z = world @ plane["normal"] + plane["offset"]
        valid = (z >= low) & (z <= high)
        x, y = np.floor(world[valid, :2]*20).astype(int).T
        x -= x0
        y = height-1-(y-y0)
        k = np.floor(z[valid]*20).astype(int)
        inside = (x>=0)&(x<width)&(y>=0)&(y<height)&(k<nz)&((k+.5)/20>=low)&((k+.5)/20<=high)
        col = y[inside]*width+x[inside]
        columns.flat[np.unique(col)] += 1
        hits.flat[np.unique(k[inside]*width*height+col)] += 1
        if i%100 == 0:
            print(i, "/", len(scans), flush=True)
    return hits, columns


def recover(old, strict, hits, columns):
    # Vertical runs in a 5 cm column or opposing supports along a shelf edge.
    supported = hits >= 2
    vertical = ndimage.minimum_filter1d(hits > 0, 3, axis=0, mode="constant").any(axis=0)
    near = ndimage.maximum_filter1d(supported, 3, axis=0, mode="constant")
    line = np.zeros_like(vertical)
    padded = np.pad(near, ((0,0),(1,1),(1,1)))
    h, w = old.shape
    for dy, dx in ((0,1),(1,0),(1,1),(1,-1)):
        left = padded[:,1-dy:1-dy+h,1-dx:1-dx+w]
        right = padded[:,1+dy:1+dy+h,1+dx:1+dx+w]
        line |= (supported & left & right).any(axis=0)
    candidate = (old == 0) & (strict == 205) & (columns >= 3)
    # Avoid filling the broad interior of uncertain bands. Never grow recursively.
    boundary = ndimage.maximum_filter(old == 254, 3)
    near_strict = ndimage.distance_transform_edt(strict != 0) <= 2
    candidate &= boundary | near_strict
    grid = strict.copy()
    grid[candidate & (vertical | line)] = 0
    return grid, dict(vertical=int((candidate & vertical).sum()), line=int((candidate & line).sum()),
                      both=int((candidate & vertical & line).sum()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("strict")
    parser.add_argument("-o", "--output", required=True)
    args = parser.parse_args()
    def directory(name):
        if not re.fullmatch(r"[\w][\w.-]*", name):
            parser.error("使用 maps 下的目录名")
        return MAPS/name
    strict_dir, target = directory(args.strict), directory(args.output)
    if target.exists():
        raise FileExistsError(target)
    settings = json.loads((strict_dir/"processing.json").read_text())
    if settings["operation"] != "offline_voxel_review":
        parser.error("输入须为 voxel_review.py 的输出")
    ref = directory(settings["reference"])
    meta = yaml.safe_load((ref/"projected_map.yaml").read_text())
    if meta != yaml.safe_load((strict_dir/"projected_map.yaml").read_text()) or meta["resolution"] != .05:
        raise ValueError("参考图坐标不一致")
    old, strict = [cv2.imread(str(p/"projected_map.pgm"),0) for p in (ref,strict_dir)]
    if old.shape != strict.shape or compare(old,strict) != settings["floor"]["published"]:
        raise ValueError("地图与报告不符")
    report = dict(operation="gentle_review", strict=args.strict, reference=ref.name,
                  source=settings["source"], low=settings["low"], high=settings["high"], range=settings["range"])
    times, _, scans = read_frames(Path(report["source"]), report)
    poses = trajectory(strict_dir/"trajectory.csv", times)
    plane = floor_plane(strict_dir/"map_merged.pcd", poses[:,:3,3])
    report["plane"] = plane
    hits, columns = count_frames(scans, poses, old.shape, meta["origin"], plane,
                                  report["low"], report["high"], report["range"])
    grid, counts = recover(old, strict, hits, columns)
    edge = (old==0) & ndimage.maximum_filter(old==254,3)
    report.update(criteria=counts, vs_reference=compare(old,grid), vs_strict=compare(strict,grid),
                  reference_edges=int(edge.sum()), restored_edges=int((edge & (strict==205) & (grid==0)).sum()))
    with TemporaryDirectory(dir=MAPS, prefix=".gentle-") as tmp:
        work = Path(tmp)
        for name in ("projected_map.yaml","trajectory.csv","map_merged.pcd"):
            shutil.copyfile(strict_dir/name,work/name)
        save(work/"projected_map.pgm",grid)
        save(work/"preview.png",grid)
        diff = cv2.cvtColor(grid,cv2.COLOR_GRAY2BGR)
        diff[(strict==205)&(grid==0)] = (20,90,230)
        save(work/"restored.png",diff)
        panels = []
        for label, image in zip(("Original","Strict","Gentle"),(old,strict,grid)):
            panel = cv2.copyMakeBorder(image,32,3,3,3,cv2.BORDER_CONSTANT,value=40)
            cv2.putText(panel,label,(10,23),cv2.FONT_HERSHEY_SIMPLEX,.65,255,1,cv2.LINE_AA)
            panels.append(panel)
        save(work/"comparison.png",np.hstack(panels))
        (work/"processing.json").write_text(json.dumps(report,indent=2))
        work.chmod(0o755)
        if target.exists():
            raise FileExistsError(target)
        work.rename(target)
    print(target,report)


if __name__ == "__main__":
    main()
