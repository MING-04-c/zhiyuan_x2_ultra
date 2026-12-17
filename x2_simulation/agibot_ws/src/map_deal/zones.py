"""Draw map-frame restrictions on an immutable trinary occupancy grid."""
import os

import cv2
import numpy as np

COLORS = {"start": (220, 80, 40), "clear": (0, 194, 255), "surveyed": (224, 100, 184), "glass": (232, 154, 0), "allowed": (46, 171, 17), "forbidden": (45, 38, 235)}
MODES = {ord("i"): "start", ord("c"): "clear", ord("v"): "surveyed", ord("g"): "glass", ord("a"): "allowed", ord("f"): "forbidden"}


def world(point, meta, height):
    x, y = point
    ox, oy, _ = meta["origin"]
    res = meta["resolution"]
    return [ox + (x + 0.5) * res, oy + (height - y - 0.5) * res]


def zone_masks(base, meta, zones):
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
        if kind == "start":
            if len(pixels) != 2 or np.array_equal(*pixels):
                raise ValueError("起始区需要中心和不同的朝向点")
            continue
        if kind == "glass":
            cv2.polylines(masks[kind], [pixels], False, 1, max(1, round(0.10 / res)))
        else:
            cv2.fillPoly(masks[kind], [pixels], 1)

    return masks


def rasterize(base, meta, zones):
    masks = zone_masks(base, meta, zones)
    grid = base.copy()
    allowed = masks["allowed"].astype(bool)
    # Operator-confirmed edits apply to the static base only, before hard exclusions.
    cleared = (masks["clear"] != 0) & (base == 0)
    surveyed = (masks["surveyed"] != 0) & (base == 205)
    grid[cleared | surveyed | (allowed & (base == 0))] = 254
    for kind in ("glass", "forbidden"):
        grid[masks[kind] != 0] = 0
    preview = cv2.cvtColor(base, cv2.COLOR_GRAY2BGR)
    if allowed.any():
        preview[allowed & (grid == 254)] = (195, 243, 200)
        contours, _ = cv2.findContours(masks["allowed"], cv2.RETR_LIST, cv2.CHAIN_APPROX_SIMPLE)
        cv2.drawContours(preview, contours, -1, COLORS["allowed"], 1)
    preview[cleared & ~allowed] = COLORS["clear"]
    preview[surveyed] = COLORS["surveyed"]
    for kind in ("glass", "forbidden"):
        preview[masks[kind] != 0] = COLORS[kind]
    for zone in reversed(zones):
        if zone["type"] == "start":
            pts = np.floor((np.asarray(zone["points_m"]) - meta["origin"][:2]) / meta["resolution"]).astype(int)
            pts[:, 1] = grid.shape[0] - 1 - pts[:, 1]
            a, b = map(tuple, pts)
            cv2.circle(preview, a, round(np.linalg.norm(pts[1] - pts[0])), COLORS["start"], 1)
            cv2.arrowedLine(preview, a, b, COLORS["start"], 2, tipLength=.3)
            break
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

    start_locked = False

    def undo():
        nonlocal start_locked, message
        start_locked = False
        message = ""
        nonlocal grid, preview
        if pending:
            pending.pop()
        elif zones:
            zones.pop()
            grid, preview = rasterize(base, meta, zones)

    def mouse(event, x, y, flags, param):
        nonlocal cursor, message, show_base, start_locked, grid, preview
        cursor = center + (np.array([x, y]) - [w/2, h/2]) / scale
        if event == cv2.EVENT_RBUTTONDOWN:
            undo()
        if event == cv2.EVENT_LBUTTONDOWN and y < h:
            show_base = False
            point = np.rint(cursor).astype(int)
            if np.all(point >= 0) and np.all(point < [width, height]):
                if mode == "start":
                    if start_locked:
                        message = "Start set. S: save map    I: redraw start"
                        return
                    if not pending:
                        px, py = point
                        message = "Click heading to finish."
                        if grid[py, px] == 205:
                            for dx, dy in [(0, 1), (1, 0), (0, -1), (-1, 0)]:
                                nx, ny = px + dx, py + dy
                                if 0 <= nx < width and 0 <= ny < height and grid[ny, nx] == 254:
                                    point = np.array([nx, ny])
                                    message = "Snapped to adjacent free cell. Click heading to finish."
                                    print(f"灰格已吸附到相邻空闲格，偏移 {meta['resolution']:.2f} 米。", flush=True)
                                    break
                            else:
                                message = "Unknown area. Click a free center or verify with V."
                                return
                        elif grid[py, px] != 254:
                            message = "Blocked center. Click another position."
                            return
                        pending.append(point.tolist())
                        return
                    if point.tolist() == pending[0]:
                        message = "Choose a different point for heading."
                        return
                    points = [world(p, meta, height) for p in (pending[0], point)]
                    zones.append({"type": "start", "points_m": points})
                    pending.clear()
                    grid, preview = rasterize(base, meta, zones)
                    start_locked = True
                    message = "Start set. S: save map    I: redraw start"
                    print("起始区已确认。按 S 保存地图，按 I 重画。", flush=True)
                    return
                if not pending or pending[-1] != point.tolist():
                    pending.append(point.tolist())
                message = ""

    cv2.namedWindow(title, cv2.WINDOW_AUTOSIZE)
    cv2.setMouseCallback(title, mouse)
    print("G 玻璃折线，A 优先通行并清底图黑格，I 起始区（点中心再点朝向，第二次点击自动确认，I 重画），F 禁行多边形。C 仅清除确认误报的黑格，V 仅放行现场确认空闲的灰格。其他区域左键加点，回车完成，右键撤销。"
          " +/- 以鼠标位置缩放，0 复位，B 对照底图，S 保存，Esc 退出。", flush=True)
    try:
        while True:
            offset = [w/2, h/2] - center * scale
            matrix = np.float32([[scale, 0, offset[0]], [0, scale, offset[1]]])
            frame = cv2.warpAffine(background if show_base else preview, matrix, (w, h),
                                   flags=cv2.INTER_NEAREST, borderValue=(46, 43, 40))
            if pending:
                points = np.rint(np.array(pending) * scale + offset).astype(np.int32)
                if mode == "start":
                    center_px = tuple(points[0])
                    tip = cursor
                    delta = np.asarray(tip) - pending[0]
                    radius = np.linalg.norm(delta)
                    tip_px = tuple(np.rint(np.asarray(tip) * scale + offset).astype(int))
                    if radius > 0:
                        cv2.circle(frame, center_px, round(radius * scale), COLORS[mode], 2)
                        cv2.arrowedLine(frame, center_px, tip_px, COLORS[mode], 2, tipLength=.32)
                    cv2.circle(frame, center_px, 4, COLORS[mode], -1)
                else:
                    cv2.polylines(frame, [points], False, COLORS[mode], 2)
                    for point in points:
                        cv2.circle(frame, tuple(point), 4, COLORS[mode], -1)
            frame = cv2.copyMakeBorder(frame, 0, 86, 0, 0, cv2.BORDER_CONSTANT, value=(31, 28, 24))
            x, y = world(cursor, meta, height)
            status = f'{("PREFERRED" if mode == "allowed" else mode.upper())}    {len(zones)} zones    ({x:.2f}, {y:.2f}) m'
            if mode == "start" and pending:
                yaw = np.degrees(np.arctan2(-delta[1], delta[0]))
                status += f"   R={radius * meta['resolution']:.2f} m   yaw={yaw:.1f} deg"
                status += "   Click heading"
            if show_base:
                status += "    BASE VIEW"
            for i, line in enumerate([status, "G Glass  A Preferred+clear  F Forbidden  C Clear  V Verify  I Start  Enter: finish  U Undo",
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
            if key == ord("i") and mode == "start":
                pending.clear()
                start_locked = False
                message = "Click start center, then heading."
                show_base = False
            elif key in MODES and not pending:
                start_locked = False
                mode = MODES[key]
                show_base = False
            elif key in (13, 10):
                if mode == "start":
                    message = ("Start set. S: save map    I: redraw start" if start_locked
                               else "Click center and heading. Second click confirms automatically.")
                    continue
                elif len(pending) < 2 or (mode != "glass" and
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
                    starts = [z for z in zones if z["type"] == "start"]
                    if starts:
                        zones[:] = [z for z in zones if z["type"] != "start"] + starts[-1:]
                    return grid, preview
    finally:
        cv2.destroyAllWindows()
