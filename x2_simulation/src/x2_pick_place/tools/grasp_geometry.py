"""Geometry for the read-only, flat-faced carton preview. Distances are metres."""

import cv2
import numpy as np


def rigid(matrix):
    t = np.asarray(matrix, dtype=float)
    if (
        t.shape != (4, 4)
        or not np.isfinite(t).all()
        or not np.allclose(t[3], [0, 0, 0, 1])
        or not np.allclose(t[:3, :3].T @ t[:3, :3], np.eye(3), atol=1e-5)
        or not np.isclose(np.linalg.det(t[:3, :3]), 1, atol=1e-5)
    ):
        raise ValueError("外参必须是有效的 4×4 刚体变换")
    return t


def camera(k, shape):
    k = np.asarray(k, dtype=float).reshape(3, 3)
    h, w = shape
    if (
        not np.isfinite(k).all()
        or min(k[0, 0], k[1, 1]) <= 0
        or not (0 <= k[0, 2] < w and 0 <= k[1, 2] < h)
        or not np.allclose([k[0, 1], k[1, 0]], 0)
        or not np.allclose(k[2], [0, 0, 1])
    ):
        raise ValueError("彩色或深度相机内参无效")
    return k


def register(rgb, depth, kc, dc, kd, dd, color_from_depth):
    """Rectify RGB and z-buffer depth samples in the same pinhole grid."""
    kc = camera(kc, rgb.shape[:2])
    kd = camera(kd, depth.shape)
    t = rigid(color_from_depth)
    v, u = np.nonzero(np.isfinite(depth) & (depth > 0))
    aligned = np.full(rgb.shape[:2], np.inf, np.float32)
    if len(u):
        uv = np.column_stack((u, v)).astype(np.float32).reshape(-1, 1, 2)
        rays = cv2.undistortPoints(uv, kd, dd).reshape(-1, 2)
        z = depth[v, u]
        xyz = np.column_stack((rays * z[:, None], z)) @ t[:3, :3].T + t[:3, 3]
        xyz = xyz[xyz[:, 2] > 0]
        pixels = np.rint((xyz @ kc.T)[:, :2] / xyz[:, 2:]).astype(int)
        x, y = pixels.T
        keep = (x >= 0) & (x < aligned.shape[1]) & (y >= 0) & (y < aligned.shape[0])
        np.minimum.at(aligned, (y[keep], x[keep]), xyz[keep, 2])
    aligned[~np.isfinite(aligned)] = np.nan
    return cv2.undistort(rgb, kc, dc), aligned


def candidate(mask, depth, k, thickness_mm):
    if not np.isfinite(thickness_mm) or thickness_mm <= 0:
        raise ValueError("请输入沿接近方向实测的盒厚（毫米）")
    inner = cv2.erode(mask.astype(np.uint8), np.ones((5, 5), np.uint8))
    v, u = np.nonzero(inner)
    z = depth[v, u]
    valid = np.isfinite(z) & (z > 0)
    fraction = float(valid.mean()) if len(z) else 0
    if valid.sum() < 50 or fraction < 0.5:
        raise ValueError(f"掩膜内有效深度不足（{fraction:.0%}）")
    # Deterministic subsampling bounds the plane fit on large masks.
    rng = np.random.default_rng(0)
    sample = np.flatnonzero(valid)
    if len(sample) > 2500:
        sample = rng.choice(sample, size=2500, replace=False)
    u, v, z = u[sample], v[sample], z[sample]
    pts = np.column_stack(((u - k[0, 2]) * z / k[0, 0], (v - k[1, 2]) * z / k[1, 1], z))
    best = np.zeros(len(pts), bool)
    for indices in rng.integers(len(pts), size=(96, 3)):
        a, b, c = pts[indices]
        n = np.cross(b - a, c - a)
        length = np.linalg.norm(n)
        if length < 1e-8:
            continue
        keep = np.abs((pts - a) @ (n / length)) < 0.004
        if keep.sum() > best.sum():
            best = keep
    if best.mean() < 0.70:
        raise ValueError(f"未找到占主导的平整盒面（平面内点 {best.mean():.0%}）")
    face = pts[best]
    origin = face.mean(axis=0)
    _, spread, axes = np.linalg.svd(face - origin, full_matrices=False)
    if spread[1] / np.sqrt(len(face)) < 0.003:
        raise ValueError("可见盒面过窄")
    normal = axes[2] * (1 if axes[2] @ origin >= 0 else -1)
    # Minimum-area rectangle gives the centre and short closing axis of the visible face.
    rect = cv2.minAreaRect(((face - origin) @ axes[:2].T).astype(np.float32))
    corners = cv2.boxPoints(rect)
    edges = np.diff(corners[:3], axis=0)
    short = min(edges, key=np.linalg.norm) @ axes[:2]
    closing = short / np.linalg.norm(short)
    surface = origin + np.asarray(rect[0]) @ axes[:2]
    center = surface + normal * thickness_mm / 2000
    return {
        "surface": surface,
        "center": center,
        "approach": normal,
        "closing": closing,
        "width_m": float(min(rect[1])),
        "valid_fraction": fraction,
        "inlier_fraction": float(best.mean()),
    }


def project(point, k):
    pixel = k @ point
    if pixel[2] <= 0:
        raise ValueError("候选点超出相机前方视野")
    return tuple(np.rint(pixel[:2] / pixel[2]).astype(int))


def scene_points(frame):
    """Sample the visible work surface and obstacles in the torso frame."""
    depth = frame["depth_m"]
    v, u = np.mgrid[:depth.shape[0]:4, :depth.shape[1]:4]
    z = depth[v, u]
    good = np.isfinite(z) & (z > .16) & (z < 1.5)
    k = frame["K"]
    u, v, z = u[good], v[good], z[good]
    xyz = np.column_stack(((u-k[0, 2])*z/k[0, 0], (v-k[1, 2])*z/k[1, 1], z))
    t = frame["torso_from_camera"]
    xyz = xyz @ t[:3, :3].T + t[:3, 3]
    xyz = xyz[(xyz[:, 0] > .12) & (xyz[:, 0] < 1.2) & (np.abs(xyz[:, 1]) < .8)]
    _, indices = np.unique(np.floor(xyz/.012).astype(int), axis=0, return_index=True)
    return xyz[indices]
