#!/usr/bin/env python3
"""Manage X2 maps and create independent OctoMap and Nav2 revisions."""
import argparse
from contextlib import contextmanager
import json
import math
import os
from pathlib import Path
import re
import shutil
import sys
from tempfile import TemporaryDirectory

import cv2
import numpy as np
import yaml

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "test/real_robot"))
from real_mapping import MAPS, load_mapping_environment, project_map

PCD = "map_merged.pcd"
GRID = "projected_map.pgm"
CONFIG = "projected_map.yaml"
UNKNOWN, FREE, BLOCKED = 205, 254, 0


def directory(name):
    if not re.fullmatch(r"[\w][\w.-]*", name):
        raise ValueError("请输入 maps 下的单个地图目录名")
    path = MAPS / name
    if path.is_symlink():
        raise ValueError("地图目录不能是符号链接")
    return path


@contextmanager
def revision(target, source, operation):
    if target.exists():
        raise ValueError(f"{target.name} 已存在，请换一个输出名称")
    with TemporaryDirectory(dir=MAPS, prefix=".map-deal-") as tmp:
        work = Path(tmp)
        report = {"source": source.name, "operation": operation}
        yield work, report
        (work / "processing.json").write_text(json.dumps(report, indent=2, ensure_ascii=False))
        if target.exists():
            raise ValueError(f"{target.name} 已存在")
        work.chmod(0o755)
        work.rename(target)
    print("已保存", target)
    print(json.dumps(report, ensure_ascii=False))


def read_grid(path):
    meta = yaml.safe_load((path / CONFIG).read_text())
    if (meta["image"] != GRID or meta.get("mode", "trinary") != "trinary"
            or meta["negate"] or meta["origin"][2] != 0 or not 0 < meta["resolution"] < float("inf")):
        raise ValueError("仅支持本项目生成的无旋转 trinary 栅格")
    grid = cv2.imread(str(path / GRID), cv2.IMREAD_GRAYSCALE)
    if grid is None or not np.isin(grid, [BLOCKED, UNKNOWN, FREE]).all():
        raise ValueError(f"{path} 的 PGM 缺失或像素值异常")
    return grid, meta


def save_grid(path, grid, meta, preview):
    if not np.any(grid == FREE):
        raise ValueError("地图无剩余空闲格，请检查投影高度或区域边界")
    for file, pixels in [(GRID, grid), ("preview.png", preview)]:
        if not cv2.imwrite(str(path / file), pixels):
            raise OSError(f"无法写入 {file}")
    (path / CONFIG).write_text(yaml.safe_dump(meta, sort_keys=False))


def clean_cloud(source, work, args, report):
    import open3d as o3d
    from scipy.spatial import cKDTree

    cloud = o3d.io.read_point_cloud(str(source / PCD))
    points = np.asarray(cloud.points)
    valid = np.isfinite(points).all(axis=1) & (points[:, 2] >= args.min_z)
    indexes = np.flatnonzero(valid)
    if not len(indexes):
        raise ValueError("高度过滤后没有点")
    tree = cKDTree(points[indexes])
    # The query point itself is included in the count.
    counts = tree.query_ball_point(tree.data, args.radius, return_length=True, workers=4)
    keep = indexes[counts > args.neighbors]
    if not len(keep) or not o3d.io.write_point_cloud(str(work / PCD), cloud.select_by_index(keep)):
        raise ValueError("过滤后没有点或无法保存 PCD")
    report.update(input_points=len(points), invalid_or_low=len(points)-len(indexes),
                  isolated=len(indexes)-len(keep), output_points=len(keep),
                  min_z=args.min_z, radius=args.radius, neighbors=args.neighbors,
                  min_height=args.min_height, max_height=args.max_height)


def align(grid, meta, shape, target):
    # ROS origins are at lower left. PGM row zero is at the top.
    res = target["resolution"]
    offset = (np.array(meta["origin"][:2]) - target["origin"][:2]) / res
    if not math.isclose(res, meta["resolution"]) or not np.allclose(offset, np.rint(offset), rtol=0, atol=1e-4):
        raise ValueError("两张地图栅格未对齐，请检查分辨率和原点")
    dx, dy = np.rint(offset).astype(int)
    transform = np.float32([[1, 0, dx], [0, 1, shape[0]-grid.shape[0]-dy]])
    return cv2.warpAffine(grid, transform, shape[::-1], flags=cv2.INTER_NEAREST, borderValue=UNKNOWN)


def clean(source, target, args):
    if (source / "zones.json").exists():
        raise ValueError("请先处理原图，再标注区域，避免丢失禁行边界")
    if not all(map(math.isfinite, [args.min_z, args.radius, args.min_height, args.max_height])) or not (
            args.radius > 0 and args.neighbors >= 0 and args.min_z <= args.min_height < args.max_height):
        raise ValueError("请检查高度、搜索半径和邻点数量")
    old, old_meta = read_grid(source) if (source / CONFIG).exists() else (None, None)
    with revision(target, source, "clean") as (work, report):
        clean_cloud(source, work, args, report)
        project_map(work, args.min_height, args.max_height)
        grid, meta = read_grid(work)
        if old is not None:
            prior = align(old, old_meta, grid.shape, meta)
            # Never turn previously unknown or occupied space into free space.
            grid[(prior != FREE) & (grid == FREE)] = UNKNOWN
            report.update(original_obstacles=int((old == BLOCKED).sum()),
                          retained_obstacles=int(((prior == BLOCKED) & (grid == BLOCKED)).sum()))
        # Suppress narrow ray traces without filling holes through walls.
        free = (grid == FREE).astype(np.uint8)
        supported = cv2.morphologyEx(free, cv2.MORPH_OPEN, np.ones((3, 3), np.uint8), borderValue=0)
        grid[(free == 1) & (supported == 0)] = UNKNOWN
        report.update(removed_thin_free=int(free.sum()-supported.sum()),
                      free=int((grid == FREE).sum()), occupied=int((grid == BLOCKED).sum()),
                      resolution=meta["resolution"])
        save_grid(work, grid, meta, grid)


def catalog():
    for path in sorted(MAPS.iterdir()):
        if path.name.startswith(".") or not (path / PCD).is_file():
            continue
        try:
            label = "仅三维"
            if (path / CONFIG).exists():
                grid, meta = read_grid(path)
                label = f'{grid.shape[1]}×{grid.shape[0]}  {meta["resolution"]} m/格'
            record = path / "processing.json"
            if record.exists():
                info = json.loads(record.read_text())
                label += f'  {info["operation"]} ← {info["source"]}'
            print(path.name, label)
        except (OSError, ValueError, KeyError, TypeError, yaml.YAMLError) as exc:
            print(path.name, "检查失败", exc)


def main():
    parser = argparse.ArgumentParser(description="X2 地图管理和区域标注，输出到新的地图目录")
    actions = parser.add_subparsers(dest="action", required=True)
    actions.add_parser("list", help="列出地图和派生关系")
    process = actions.add_parser("clean", help="清理点云并调用 OctoMap 重投影")
    process.add_argument("--min-z", type=float, default=-2.0, help="保留点云的最低 Z，米")
    process.add_argument("--radius", type=float, default=0.12, help="邻域半径，米")
    process.add_argument("--neighbors", type=int, default=3, help="最少其他邻点数")
    process.add_argument("--min-height", type=float, default=-0.65)
    process.add_argument("--max-height", type=float, default=0.50)
    edit = actions.add_parser("edit", help="图形标注玻璃、优先通行和禁行区域")
    rebuild = actions.add_parser("rebuild", help="从标注底图和原有区域生成优先通行版")
    for action in [process, edit, rebuild]:
        action.add_argument("name")
        action.add_argument("-o", "--output", help="新地图名")
    args = parser.parse_args()
    if args.action == "list":
        return catalog()
    source = directory(args.name)
    target = directory(args.output or args.name + ("-clean" if args.action == "clean" else "-nav"))
    if not (source / PCD).is_file():
        parser.error(f"缺少三维地图 {source / PCD}")
    if target.exists():
        parser.error(f"{target.name} 已存在，请用 -o 指定新地图名")
    if args.action == "clean":
        if os.environ.get("X2_REAL_MAPPING_ENV_READY") != "1":
            load_mapping_environment(__file__)
        clean(source, target, args)
    else:
        from zones import edit_zones, rasterize, zone_masks
        grid, meta = read_grid(source)
        zones = []
        if (source / "zones.json").exists():
            zones = json.loads((source / "zones.json").read_text())
            shape = grid.shape
            grid = cv2.imread(str(source / "base.pgm"), cv2.IMREAD_GRAYSCALE)
            if grid is None or grid.shape != shape:
                raise ValueError("标注底图缺失或尺寸错误")
        if not np.isin(grid, [BLOCKED, UNKNOWN, FREE]).all():
            raise ValueError("标注底图像素值异常")
        if args.action == "rebuild" and not zones:
            raise ValueError("未找到已保存的区域")
        result = rasterize(grid, meta, zones) if args.action == "rebuild" else edit_zones(grid, meta, zones)
        if result is None:
            return
        edited, preview = result
        with revision(target, source, "zones") as (work, report):
            shutil.copyfile(source / PCD, work / PCD)
            if not cv2.imwrite(str(work / "base.pgm"), grid):
                raise OSError("无法保存标注底图")
            (work / "zones.json").write_text(json.dumps(zones, indent=2))
            meta["free_thresh"] = 0.196
            save_grid(work, edited, meta, preview)
            preferred = zone_masks(grid, meta, zones)["allowed"].astype(bool)
            if preferred.any():
                # Nav2 raw map encodes occupancy directly. Keep unknown and lethal cells intact.
                costs = np.where(edited == BLOCKED, 100, np.where(edited == UNKNOWN, 255,
                                 np.where(preferred, 0, 15))).astype(np.uint8)
                if not cv2.imwrite(str(work / "planning.pgm"), costs):
                    raise OSError("无法保存规划地图")
                planning = dict(meta, image="planning.pgm", mode="raw")
                (work / "planning.yaml").write_text(yaml.safe_dump(planning, sort_keys=False))
                report.update(preferred_free=int((costs == 0).sum()), other_free=int((costs == 15).sum()))
            report.update(zones=len(zones), free=int((edited == FREE).sum()))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError, KeyError, yaml.YAMLError, cv2.error) as exc:
        sys.exit(f"地图处理失败 {exc}")
