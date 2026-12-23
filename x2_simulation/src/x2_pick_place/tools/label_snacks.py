"""Review one RGB frame and export verified YOLO instance polygons."""

import hashlib
import json
import tkinter as tk
from datetime import datetime
from tkinter import messagebox

import cv2
import numpy as np


def write_sample(root, side, image, names, polygons, split):
    digest = hashlib.sha256(json.dumps(names).encode()).hexdigest()[:10]
    folder = root / digest
    for kind in ("images", "labels"):
        for subset in ("train", "val"):
            (folder / kind / subset).mkdir(parents=True, exist_ok=True)
    config = folder / "data.yaml"
    if not config.exists():
        config.write_text(
            "train: images/train\nval: images/val\nnames: "
            + json.dumps(names, ensure_ascii=False)
            + "\n"
        )
    key = datetime.now().strftime("%Y%m%d_%H%M%S_%f") + "_" + side
    target = folder / "images" / split / (key + ".png")
    lines = []
    for idx, points in polygons:
        values = " ".join(f"{coord:.6f}" for point in points for coord in point)
        lines.append(f"{idx} {values}\n")
    if not cv2.imwrite(str(target), image):
        raise OSError("原图写入失败")
    try:
        (folder / "labels" / split / (key + ".txt")).write_text("".join(lines))
    except OSError:
        target.unlink()
        raise
    return folder


def review(parent, root, side, image, labels, drafts, note):
    names = [name for _, name in labels]
    dialog = tk.Toplevel(parent)
    dialog.title("标注商品 · 左键描轮廓，右键撤回顶点")
    dialog.configure(bg="#152432")
    dialog.transient(parent)
    dialog.grab_set()
    polygons = list(drafts)
    pending = []
    h, w = image.shape[:2]
    scale = min(
        (dialog.winfo_screenwidth() - 100) / w,
        (dialog.winfo_screenheight() - 230) / h,
        1.6,
    )
    width, height = round(w * scale), round(h * scale)
    photo = tk.PhotoImage(
        data=cv2.imencode(".png", cv2.resize(image, (width, height)))[1].tobytes()
    )
    canvas = tk.Canvas(dialog, width=width, height=height, highlightthickness=0)
    canvas.pack()
    canvas.photo = photo
    canvas.create_image(0, 0, image=photo, anchor="nw")
    controls = tk.Frame(dialog, bg="#152432")
    controls.pack(fill="x", padx=8, pady=6)
    selected = tk.StringVar(value=names[0])
    split = tk.StringVar(value="train")
    status = tk.Label(dialog, bg="#152432", fg="white")
    status.pack(pady=5)

    def redraw():
        canvas.delete("outline")
        for i, (index, points) in enumerate(polygons):
            coords = [(x * width, y * height) for x, y in points]
            canvas.create_polygon(
                coords, outline="#52f5a7", fill="", width=2, tags="outline"
            )
            x, y = coords[0]
            canvas.create_text(
                x,
                max(y, 20),
                anchor="sw",
                text=f"{i + 1} {names[index]}",
                fill="yellow",
                tags="outline",
            )
        if pending:
            coords = [(x * width, y * height) for x, y in pending]
            if len(coords) > 1:
                canvas.create_line(coords, fill="orange", width=2, tags="outline")
            for x, y in coords:
                canvas.create_oval(
                    x - 3, y - 3, x + 3, y + 3, fill="orange", tags="outline"
                )
        status.configure(
            text=f"共 {len(polygons)} 件 · 逐件核对绿色轮廓。左键描边，右键撤点，完成一件后再保存整张。"
        )

    def add(event):
        pending.append((event.x / width, event.y / height))
        redraw()

    def undo(event=None):
        if pending:
            pending.pop()
        elif event is None and polygons:
            polygons.pop()
        redraw()

    def finish():
        if len(pending) < 3 or cv2.contourArea(np.array(pending, np.float32)) == 0:
            status.configure(text="请描出至少三个不共线的顶点")
            return
        polygons.append((names.index(selected.get()), pending.copy()))
        pending.clear()
        redraw()

    def save():
        if pending:
            status.configure(text="还有未闭合的轮廓，请先完成或撤回")
            return
        if not polygons and not messagebox.askyesno(
            "空标签", "确认画面中没有任何目标类别，保存为背景图？", parent=dialog
        ):
            return
        try:
            folder = write_sample(root, side, image, names, polygons, split.get())
        except OSError as exc:
            status.configure(text=str(exc))
            return
        note.configure(text=f"已保存 {len(polygons)} 个实例 · {folder} · {split.get()}")
        dialog.destroy()

    canvas.bind("<Button-1>", add)
    canvas.bind("<Button-3>", undo)
    tk.OptionMenu(controls, selected, *names).pack(side="left")
    tk.Button(controls, text="完成一件", command=finish).pack(side="left")
    tk.Button(controls, text="撤销", command=undo).pack(side="left")

    def clear():
        pending.clear()
        polygons.clear()
        redraw()

    tk.Button(controls, text="清空重画", command=clear).pack(side="left")
    tk.OptionMenu(controls, split, "train", "val").pack(side="right")
    tk.Button(controls, text="确认保存 YOLO", command=save, bg="#63e6b4").pack(
        side="right"
    )
    redraw()
