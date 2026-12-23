"""Segment overlapping head-image crops selected by measured work-area depth."""
import numpy as np

from refine_target import check_snack_extent, surface


def in_work_area(points):
    x, y, z = points.T
    return (x > .18) & (x < .95) & (abs(y) < .50) & (z > -.22) & (z < .45)


def head_regions(frame):
    depth = frame["depth_m"]
    h, w = depth.shape
    k = frame["K"]
    t = frame["torso_from_camera"]
    v, u = np.mgrid[:h:8, :w:8]
    z = depth[v, u].ravel()
    u, v = u.ravel(), v.ravel()
    valid = np.isfinite(z) & (z > .10) & (z < 2.)
    u, v, z = u[valid], v[valid], z[valid]
    points = np.column_stack(((u-k[0,2])*z/k[0,0], (v-k[1,2])*z/k[1,1], z))
    keep = in_work_area(points @ t[:3,:3].T + t[:3,3])
    if keep.sum() < 30:
        return []
    # Expand the measured foreground to include packages above the table.
    x0, x1 = np.percentile(u[keep], [2,98]) + np.array([-.06,.06])*w
    y0, y1 = np.percentile(v[keep], [2,98]) + np.array([-.15,.05])*h
    x0, x1 = int(max(0,x0)), int(min(w,x1))
    y0, y1 = int(max(0,y0)), int(min(h,y1))
    width = min(x1-x0, max(round(w*.34), round((x1-x0)*.52)))
    return list(dict.fromkeys((int(x), y0, int(x)+width, y1)
                              for x in np.linspace(x0, x1-width, 3)))


def segment_regions(frame, regions, detect):
    """Return original-resolution masks and reject cropped or scene-sized instances."""
    image, depth, k = frame["bgr"], frame["depth_m"], frame["K"]
    t = frame["torso_from_camera"]
    candidates = []
    for x0, y0, x1, y1 in regions:
        for name, score, mask in detect(image[y0:y1,x0:x1]):
            if mask[0].any() or mask[-1].any() or mask[:,0].any() or mask[:,-1].any():
                continue
            full = np.zeros(depth.shape, np.uint8)
            full[y0:y1,x0:x1] = mask
            try:
                check_snack_extent(full, depth, k)
                point = surface(full, depth, k)
            except ValueError:
                continue
            if in_work_area((t[:3,:3] @ point + t[:3,3])[None, :])[0]:
                candidates.append((name, score, full))
    accepted = []
    for item in sorted(candidates, key=lambda i: i[1], reverse=True):
        mask = item[2]
        if any(np.count_nonzero(mask & other) > .5*np.count_nonzero(mask | other)
               for _, _, other in accepted):
            continue
        accepted.append(item)
    return accepted
