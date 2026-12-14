#!/usr/bin/env python3
"""Merge registered FAST-LIO scan chunks into one map for OctoMap and NDT."""

import argparse
import math
import re
from pathlib import Path
from tempfile import TemporaryDirectory

import open3d as o3d


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('scan_directory', type=Path, nargs='?', default=Path.cwd())
    parser.add_argument('--voxel-size', type=float, default=0.05, help='Downsample resolution in metres')
    args = parser.parse_args()
    if not math.isfinite(args.voxel_size) or args.voxel_size <= 0:
        parser.error('--voxel-size must be a positive finite number')

    scans = []
    for path in args.scan_directory.glob('scans_*.pcd'):
        match = re.fullmatch(r'scans_(\d+)\.pcd', path.name)
        if match and path.is_file():
            scans.append((int(match[1]), path))
    if not scans:
        parser.exit(1, f'No scans_<number>.pcd files in {args.scan_directory}\n')

    merged = o3d.geometry.PointCloud()
    for _, path in sorted(scans):
        cloud = o3d.io.read_point_cloud(str(path), remove_nan_points=True, remove_infinite_points=True)
        if cloud.is_empty():
            parser.exit(1, f'Could not read any valid points from {path}\n')
        print(f'{path.name}: {len(cloud.points)} points')
        merged += cloud

    merged = merged.voxel_down_sample(args.voxel_size)
    output = args.scan_directory / 'map_merged.pcd'
    with TemporaryDirectory(dir=args.scan_directory) as directory:
        prepared = Path(directory) / output.name
        if not o3d.io.write_point_cloud(str(prepared), merged):
            parser.exit(1, f'Could not write {output}\n')
        prepared.replace(output)
    print(f'Saved {len(merged.points)} points to {output}')


if __name__ == '__main__':
    main()
