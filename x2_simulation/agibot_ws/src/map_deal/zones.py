"""Draw map-frame restrictions on an immutable trinary occupancy grid."""
import os

import cv2
import numpy as np

COLORS = {"glass": (232, 154, 0), "allowed": (46, 171, 17), "forbidden": (45, 38, 235)}
MODES = {ord("g"): "glass", ord("a"): "allowed", ord("f"): "forbidden"}


def world(point, meta, height):
    x, y = point
    ox, oy, _ = meta["origin"]
    res = meta["resolution"]
    return [ox + (x + 0.5) * res, oy + (height - y - 0.5) * res]


def rasterize(base, meta, zones):
    masks = {kind: np.zeros_like(base) for kind in COLORS}
    res = meta["resolution"]
    origin = meta["origin"][:2]
    for zone in zones:
        kind = zone["type"]
        coords = (np.asarray(zone["points_m"]) - origin) / res
        if not np.isfinite(coords).all() or np.any(coords < 0) or np.any(coords >= base.shape[::-1]):
            raise ValueError("标注超出地图范围")
        pixels = np.floor(coords).astype(np.int32)
        pixels[:, 1] = base.shape[0] - 1 - pixels[:, 1]
        if kind == "glass":
            cv2.polylines(masks[kind], [pixels], False, 1, max(1, round(0.10 / res)))
        else:
            cv2.fillPoly(masks[kind], [pixels], 1)

    grid = base.copy()
    allowed = masks["allowed"].astype(bool)
    if allowed.any():
        grid[~allowed] = 0
    for kind in ("glass", "forbidden"):
        grid[masks[kind] != 0] = 0
    preview = cv2.cvtColor(base, cv2.COLOR_GRAY2BGR)
    if allowed.any():
        preview[~allowed] //= 3
        preview[allowed & (base == 254)] = (195, 243, 200)
        contours, _ = cv2.findContours(masks["allowed"], cv2.RETR_LIST, cv2.CHAIN_APPROX_SIMPLE)
        cv2.drawContours(preview, contours, -1, COLORS["allowed"], 1)
    for kind in ("glass", "forbidden"):
        preview[masks[kind] != 0] = COLORS[kind]
    return grid, preview


def edit_zones(base, meta, zones):
    if not os.environ.get("DISPLAY"):
        raise ValueError("请进入带 DISPLAY 的图形容器")
    title = "X2 | Map zones"
    height, width = base.shape
    w, h = 960, 660
    fit = min((w-20)/width, (h-20)/height)
    scale = fit
    center = np.array([(width-1)/2, (height-1)/2])
    origin = center.copy()
    cursor = center.copy()
    mode = "glass"
    pending = []
    grid, preview = rasterize(base, meta, zones)
    background = cv2.cvtColor(base, cv2.COLOR_GRAY2BGR)
    show_base = False
    message = ""

    def undo():
        nonlocal grid, preview
        if pending:
            pending.pop()
        elif zones:
            zones.pop()
            grid, preview = rasterize(base, meta, zones)

    def mouse(event, x, y, flags, param):
        nonlocal cursor, message, show_base
        cursor = center + (np.array([x, y]) - [w/2, h/2]) / scale
        if event == cv2.EVENT_RBUTTONDOWN:
            undo()
        if event == cv2.EVENT_LBUTTONDOWN and y < h:
            show_base = False
            point = np.rint(cursor).astype(int)
            if np.all(point >= 0) and np.all(point < [width, height]):
                if not pending or pending[-1] != point.tolist():
                    pending.append(point.tolist())
                message = ""

    cv2.namedWindow(title, cv2.WINDOW_AUTOSIZE)
    cv2.setMouseCallback(title, mouse)
    print("G 玻璃折线，A 通行多边形，F 禁行多边形。左键加点，回车完成，右键撤销。"
          " +/- 以鼠标位置缩放，0 复位，B 对照底图，S 保存，Esc 退出。", flush=True)
    try:
        while True:
            offset = [w/2, h/2] - center * scale
            matrix = np.float32([[scale, 0, offset[0]], [0, scale, offset[1]]])
            frame = cv2.warpAffine(background if show_base else preview, matrix, (w, h),
                                   flags=cv2.INTER_NEAREST, borderValue=(46, 43, 40))
            if pending:
                points = np.rint(np.array(pending) * scale + offset).astype(np.int32)
                cv2.polylines(frame, [points], False, COLORS[mode], 2)
                for point in points:
                    cv2.circle(frame, tuple(point), 4, COLORS[mode], -1)
            frame = cv2.copyMakeBorder(frame, 0, 86, 0, 0, cv2.BORDER_CONSTANT, value=(31, 28, 24))
            x, y = world(cursor, meta, height)
            status = f'{mode.upper()}    {len(zones)} zones    ({x:.2f}, {y:.2f}) m'
            if show_base:
                status += "    BASE VIEW"
            for i, line in enumerate([status, "G Glass   A Allowed   F Forbidden   Click: vertex   Enter: finish   Right click: undo",
                                      message or "+/- Zoom at cursor    0 Fit    B Compare    S Save    Esc Quit"]):
                cv2.putText(frame, line, (18, h+22+i*26), cv2.FONT_HERSHEY_SIMPLEX, .57,
                            COLORS[mode] if i == 0 else (240, 240, 240), 1, cv2.LINE_AA)
            cv2.imshow(title, frame)
            key = cv2.waitKey(45) & 255
            # GTK can report -1 for WND_PROP_VISIBLE even for an open window.
            if cv2.getWindowImageRect(title)[2] <= 0:
                return None
            if key == 255:
                continue
            message = ""
            if 65 <= key <= 90:
                key += 32
            if key == 27:
                return None
            if key in MODES and not pending:
                mode = MODES[key]
                show_base = False
            elif key in (13, 10):
                if len(pending) < 2 or (mode != "glass" and
                        (len(pending) < 3 or not cv2.contourArea(np.int32(pending)))):
                    message = "Add vertices: glass needs a line, areas need a polygon."
                    continue
                zones.append({"type": mode, "points_m": [world(p, meta, height) for p in pending]})
                pending.clear()
                grid, preview = rasterize(base, meta, zones)
                show_base = False
            elif key in (ord("u"), 8):
                undo()
            elif key == ord("b"):
                show_base = not show_base
            elif key in (ord("+"), ord("="), ord("-")):
                scale = np.clip(scale * (0.5 if key == ord("-") else 2), fit, max(16, fit))
                center = origin if scale == fit else np.clip(cursor, 0, [width-1, height-1])
                cursor = center.copy()
            elif key == ord("0"):
                scale, center = fit, origin.copy()
            elif pending and (key == ord("s") or key in MODES):
                message = "Finish with Enter or undo vertices before saving or switching."
            elif key == ord("s"):
                if not zones or not np.any(grid == 254):
                    message = "Add zones and leave some free space before saving."
                else:
                    return grid, preview
    finally:
        cv2.destroyAllWindows()
