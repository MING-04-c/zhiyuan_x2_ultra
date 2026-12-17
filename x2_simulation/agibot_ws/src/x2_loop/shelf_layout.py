"""Offline, map-specific shelf annotations for shelf-02-gentle-edge."""
import argparse
import hashlib
import json
import re
import shutil
from tempfile import TemporaryDirectory
from pathlib import Path

import cv2
import numpy as np
import yaml

MAPS = Path(__file__).resolve().parents[2]/"maps"
SOURCE = "shelf-02-gentle-edge"
DIGEST = "254840bdf91a7cd3d91e56c4e2f16857520db32d0203051be0a591dce86ce657"
# Approximate screenshot coordinates, derived from the three hand-drawn outlines.
# u follows the shelf length, v increases towards the upper right.
ROWS = [(-62,-38,-2,137), (-11,10,-3,136), (37,61,-3,136)]
AXIS = np.array([.62,.785])
AXIS /= np.linalg.norm(AXIS)
SIDE = np.array([AXIS[1],-AXIS[0]])
ANCHOR = np.array([220.,168.])
SCALE = 1.59
OFFSET = np.array([-59.5,-84.])


def save(path, image):
    if not cv2.imwrite(str(path), image):
        raise OSError(path)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("-o","--output",required=True)
    args = p.parse_args()
    if not re.fullmatch(r"[\w][\w.-]*",args.output):
        p.error("使用新地图名")
    target = MAPS/args.output
    if target.exists():
        raise FileExistsError(target)
    src = MAPS/SOURCE
    strict = MAPS/"shelf-02-voxel"
    path = src/"projected_map.pgm"
    if hashlib.sha256(path.read_bytes()).hexdigest() != DIGEST:
        raise ValueError("底图已变，不能复用此截图标注")
    meta = yaml.safe_load((src/"projected_map.yaml").read_text())
    if (meta != yaml.safe_load((strict/"projected_map.yaml").read_text())
            or meta["origin"] != [-9.85,-13.45,0.] or meta["resolution"] != .05):
        raise ValueError("坐标不匹配")
    before = cv2.imread(str(path),0)
    base = cv2.imread(str(strict/"projected_map.pgm"),0)
    if not np.all((base==before)|((base==205)&(before==0))):
        raise ValueError("严格版与温和版不匹配")
    y,x = np.indices(before.shape)
    delta = np.stack([x,y],axis=-1)*SCALE+OFFSET-ANCHOR
    u,v = delta@AXIS, delta@SIDE
    mask = np.zeros_like(before,dtype=bool)
    shelves = []
    for left,right,start,end in ROWS:
        inside = (u>=start)&(u<=end)&(v>=left)&(v<=right)
        mask |= inside
        corners = []
        for a,b in [(start,left),(start,right),(end,right),(end,left)]:
            col,row = (ANCHOR+a*AXIS+b*SIDE-OFFSET)/SCALE
            corners.append([round(meta["origin"][0]+(col+.5)*.05,3),
                            round(meta["origin"][1]+(len(y)-row-.5)*.05,3)])
        shelves.append(dict(corners_xy_m=corners, cells=int(inside.sum()),
                            prior_black_fraction=round(float((before[inside]==0).mean()),3)))
    # Only withdraw previous heuristic restorations between/near the shelves.
    zone = (u>=-3)&(u<=146)&(v>=-70)&(v<=69)
    revert = zone & ~mask & (before==0) & (base==205)
    after = before.copy()
    after[revert] = 205
    after[mask] = 0
    if np.any((after==254)&(before!=254)) or np.any(after[base==0]!=0):
        raise ValueError("违反障碍保留条件")
    report = dict(source=SOURCE, operation="manual_shelf_layout", measured=False,
                  shelves=shelves, occupied_to_unknown=int(revert.sum()),
                  free_to_occupied=int((mask&(before==254)).sum()),
                  unknown_to_occupied=int((mask&(before==205)).sum()))
    overlay = cv2.cvtColor(before,cv2.COLOR_GRAY2BGR)
    outline = mask & ~cv2.erode(mask.astype('uint8'),np.ones((3,3),np.uint8)).astype(bool)
    overlay[outline] = (25,35,235)
    overlay[revert] = (230,135,0)
    views = []
    for title,img in [('Gentle',before),('Shelf outlines',overlay),('Adjusted',after)]:
        if img.ndim == 2:
            img = cv2.cvtColor(img,cv2.COLOR_GRAY2BGR)
        panel = cv2.resize(img[118:275,118:280],None,fx=3,fy=3,interpolation=cv2.INTER_NEAREST)
        panel = cv2.copyMakeBorder(panel,34,3,3,3,cv2.BORDER_CONSTANT,value=(48,41,37))
        cv2.putText(panel,title,(14,24),cv2.FONT_HERSHEY_SIMPLEX,.68,(255,255,255),1,cv2.LINE_AA)
        views.append(panel)
    with TemporaryDirectory(dir=MAPS,prefix=".shelf-") as tmp:
        work = Path(tmp)
        for name in ("map_merged.pcd","trajectory.csv","projected_map.yaml"):
            shutil.copyfile(src/name,work/name)
        save(work/"comparison.png",np.hstack(views))
        save(work/"shelves.png",mask.astype(np.uint8)*255)
        save(work/"projected_map.pgm",after)
        save(work/"preview.png",after)
        (work/"processing.json").write_text(json.dumps(report,indent=2))
        work.chmod(0o755)
        if target.exists():
            raise FileExistsError(target)
        work.rename(target)
    print(target,report)


if __name__ == "__main__":
    main()
