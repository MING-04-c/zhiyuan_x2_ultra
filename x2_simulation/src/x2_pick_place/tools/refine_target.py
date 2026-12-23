"""Associate one segmented surface with a predicted 3-D point (metres)."""
import cv2
import numpy as np


def check_snack_extent(mask, depth, k):
    """Reject scene-sized masks in rectified metric depth or optical XYZ."""
    z = depth if depth.ndim == 2 else depth[:, :, 2]
    v, u = np.where((mask != 0) & np.isfinite(z) & (z > .03))
    if len(u) < 50:
        return
    if depth.ndim == 3:
        points = depth[v, u]
    else:
        z = z[v, u]
        points = np.column_stack(((u-k[0,2])*z/k[0,0], (v-k[1,2])*z/k[1,1], z))
    extent = np.diff(np.percentile(points, [5, 95], axis=0), axis=0).max()
    if extent > .40:
        raise ValueError(f"轮廓内三维跨度 {extent*1000:.0f} mm，超过单件零食上限 400 mm，请重新取帧")


def surface(mask, depth, k, distortion=None):
    xyz = depth if depth.ndim == 3 else None
    if xyz is not None:
        depth = xyz[:, :, 2]
    inner = cv2.erode(mask.astype(np.uint8), np.ones((5, 5), np.uint8)).astype(bool)
    valid = inner & np.isfinite(depth) & (depth > .03)
    if valid.sum() < max(50, inner.sum() * .5):
        raise ValueError("目标轮廓内有效深度不足")
    distance = cv2.distanceTransform(np.pad(valid.astype(np.uint8), 1), cv2.DIST_L2, 5)[1:-1, 1:-1]
    v, u = np.unravel_index(distance.argmax(), distance.shape)
    if distance[v, u] < 4:
        raise ValueError("目标内缺少连续深度")
    z = depth[v-2:v+3, u-2:u+3]
    if np.ptp(z) > .025:
        raise ValueError("轮廓内局部深度跳变")
    if xyz is not None:
        return np.median(xyz[v-2:v+3, u-2:u+3], axis=(0, 1))
    ray = cv2.undistortPoints(np.float64([[[u, v]]]), k, distortion).ravel()
    return np.r_[ray, 1.] * np.median(z)


def associate(items, label, expected, depth, k, tolerance, distortion=None):
    matches = []
    for name, score, mask in items:
        if name.split(" · ")[0] != label.split(" · ")[0]:
            continue
        try:
            check_snack_extent(mask, depth, k)
            point = surface(mask, depth, k, distortion)
        except ValueError:
            continue
        if np.linalg.norm(point - expected) <= tolerance:
            matches.append((point, score, mask))
    if len(matches) != 1:
        raise ValueError(f"预计位置附近有 {len(matches)} 个同类有效实例，无法唯一关联")
    return matches[0]

