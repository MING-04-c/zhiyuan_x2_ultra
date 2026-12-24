#!/usr/bin/env python3
"""Three-point wrist-camera calibration from an aligned RGB-D frame.

The three image clicks correspond to fixed URDF link origins. The script solves
T_torso_camera with a rigid three-point fit and writes matrices for RViz review.
"""
from __future__ import annotations
import json
from pathlib import Path
import tkinter as tk
from PIL import Image, ImageTk, ImageDraw
import numpy as np

ROOT = Path(__file__).resolve().parents[3]
OUT = Path('/tmp/x2_wrist_three_point_calibration.json')
IMAGE = Path('/tmp/rs_color.jpg')
DEPTH = Path('/tmp/rs_depth.u16')
TF = Path('/tmp/x2_tf_matrix.txt')

POINTS = [
    ('A 右窄指尖端', np.array([0.00205959, 0.01209364, -0.16748883])),
    ('B 右宽指尖端', np.array([0.00186005, -0.01172965, -0.16745090])),
    ('C 右窄指根部', np.array([0.00196000, 0.02186532, -0.13590436])),
]


def read_tf(path):
    lines = path.read_text().splitlines()
    rows = []
    for line in lines:
        if line.strip().startswith(('0.', '-0.', '1.0', '0.0')) and len(line.split()) == 4:
            rows.append([float(v) for v in line.split()])
    if len(rows) != 4:
        raise RuntimeError('无法读取 torso_link 到 right_wrist_roll_link 的 TF')
    return np.asarray(rows, dtype=float)


def rigid_fit(source, target):
    source_mean = source.mean(axis=0)
    target_mean = target.mean(axis=0)
    a = source - source_mean
    b = target - target_mean
    u, _, vt = np.linalg.svd(a.T @ b)
    r = vt.T @ u.T
    if np.linalg.det(r) < 0:
        vt[-1] *= -1
        r = vt.T @ u.T
    t = target_mean - r @ source_mean
    transform = np.eye(4)
    transform[:3, :3] = r
    transform[:3, 3] = t
    return transform


def read_depth_point(depth, u, v, fx, fy, cx, cy, scale):
    x0, x1 = max(0, u - 3), min(depth.shape[1], u + 4)
    y0, y1 = max(0, v - 3), min(depth.shape[0], v + 4)
    values = depth[y0:y1, x0:x1]
    values = values[values > 0]
    if len(values) < 5:
        raise ValueError(f'像素 ({u},{v}) 周围深度无效')
    z = float(np.median(values)) * scale
    return np.array([(u - cx) * z / fx, (v - cy) * z / fy, z])


def main():
    image = Image.open(IMAGE).convert('RGB')
    depth = np.fromfile(DEPTH, dtype='<u2').reshape(image.height, image.width)
    meta = Path('/tmp/rs_meta.txt').read_text().split()
    fx = float(meta[4]); fy = float(meta[6]); cx = float(meta[8]); cy = float(meta[10]); scale = float(meta[12])
    torso_from_wrist = read_tf(TF)
    urdf_points = np.stack([p for _, p in POINTS])
    torso_points = (torso_from_wrist[:3, :3] @ urdf_points.T).T + torso_from_wrist[:3, 3]

    root = tk.Tk(); root.title('X2 右腕相机三点标定')
    canvas = tk.Canvas(root, width=image.width, height=image.height)
    canvas.pack()
    photo = ImageTk.PhotoImage(image)
    canvas.create_image(0, 0, anchor='nw', image=photo)
    info = tk.Label(root, text='')
    info.pack()
    selected = []
    marks = []

    def redraw():
        canvas.delete('marks')
        for i, (u, v) in enumerate(selected):
            canvas.create_oval(u-6, v-6, u+6, v+6, outline='red', width=2, tags='marks')
            canvas.create_text(u+10, v-10, text=POINTS[i][0][0], fill='red', anchor='w', tags='marks')

    def click(event):
        if len(selected) >= 3:
            return
        selected.append((event.x, event.y))
        redraw()
        if len(selected) < 3:
            info.config(text=f'已选 {POINTS[len(selected)][0]}，请点击该参考点')
        else:
            info.config(text='三个点已选，点击“计算相机坐标系”')

    def calculate():
        if len(selected) != 3:
            info.config(text='需要先选择三个点')
            return
        try:
            camera_points = np.stack([read_depth_point(depth, u, v, fx, fy, cx, cy, scale) for u, v in selected])
            torso_from_camera = rigid_fit(camera_points, torso_points)
            wrist_from_camera = np.linalg.solve(torso_from_wrist, torso_from_camera)
            residual = np.linalg.norm((camera_points @ torso_from_camera[:3, :3].T + torso_from_camera[:3, 3]) - torso_points, axis=1)
            result = {
                'image_points_uv': selected,
                'camera_points_m': camera_points.tolist(),
                'urdf_points_wrist_m': urdf_points.tolist(),
                'torso_points_m': torso_points.tolist(),
                'torso_from_wrist': torso_from_wrist.tolist(),
                'torso_from_camera': torso_from_camera.tolist(),
                'wrist_from_camera': wrist_from_camera.tolist(),
                'camera_axes_in_torso': [torso_from_camera[:3, i].tolist() for i in range(3)],
                'fit_residual_m': residual.tolist(),
                'fit_rms_m': float(np.sqrt(np.mean(residual ** 2))),
                'source': 'three URDF link origins + aligned D405 depth',
            }
            OUT.write_text(json.dumps(result, indent=2) + '\n', encoding='utf-8')
            info.config(text=f'完成，RMS={result["fit_rms_m"]*1000:.1f} mm，结果已保存到 {OUT}')
            button.config(state='disabled')
        except Exception as exc:
            info.config(text=f'计算失败：{exc}')

    canvas.bind('<Button-1>', click)
    button = tk.Button(root, text='计算相机坐标系', command=calculate)
    button.pack(pady=6)
    info.config(text=f'请点击 {POINTS[0][0]}')
    root.mainloop()

if __name__ == '__main__':
    main()
