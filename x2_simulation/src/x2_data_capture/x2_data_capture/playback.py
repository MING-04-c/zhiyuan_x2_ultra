"""Desktop timeline for offline review of X2 demonstrations."""

import argparse
from bisect import bisect_left, bisect_right
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import TemporaryDirectory
import time
import tkinter as tk
from tkinter import filedialog, messagebox, ttk

import cv2

from .episode import CAMERAS, Episode, JOINTS, RGB, SECOND, STATE_TOPICS
from .playback_demo import demo_bag
from .playback_model import RobotView, load_model
from .verify_episode import REQUIRED_TOPICS

BG = "#101720"
PANEL = "#1b2837"
TEXT = "#eef4fa"
MUTED = "#a7b9cc"
MINT = "#65e1ba"
AMBER = "#ffc077"


def clock(seconds):
    minutes, seconds = divmod(round(seconds, 3), 60)
    return f"{int(minutes):02d}:{seconds:06.3f}"


def label(parent, text, size=11, color=TEXT):
    return tk.Label(parent, text=text, bg=parent["bg"], fg=color, font=("Sans", size), anchor="w")


def button(parent, text, command, primary=False):
    widget = tk.Button(parent, text=text, command=command, relief="flat", bd=0,
                       padx=14, pady=7, cursor="hand2", font=("Sans", 11),
                       fg=BG if primary else TEXT, bg=MINT if primary else "#304258",
                       activebackground="#95eed2", activeforeground=BG)
    widget.pack(side="left", padx=4)
    return widget


def show_image(canvas, image, empty=""):
    canvas.delete("all")
    w, h = canvas.winfo_width(), canvas.winfo_height()
    if image is None:
        canvas.photo = None
        canvas.create_text(w / 2, h / 2, text=empty, fill=MUTED, width=max(1, w - 12))
        return
    scale = min(w / image.shape[1], h / image.shape[0])
    size = tuple(max(1, round(n * scale)) for n in (image.shape[1], image.shape[0]))
    data = cv2.resize(image, size)
    header = f"P6\n{size[0]} {size[1]}\n255\n".encode()
    canvas.photo = tk.PhotoImage(data=header + data.tobytes(), format="PPM")
    canvas.create_image(w / 2, h / 2, image=canvas.photo)


class Player:
    def __init__(self, root, temp):
        self.root = root
        self.temp = temp
        self.pool = ThreadPoolExecutor(max_workers=2)
        self.model = self.pool.submit(load_model)
        self.robot = self.episode = self.loading = self.frame = None
        self.playing = False
        self.offset = 0
        self.dirty = True
        self.last_tick = time.monotonic()
        self.depth = tk.BooleanVar()
        self.speed = tk.StringVar(value="1×")
        self.directory = Path("/x2_data/out/snack_episodes")
        self.directory = next(p for p in (self.directory, *self.directory.parents) if p.is_dir())
        root.title("X2 · MCAP 离线回放")
        root.configure(bg=BG)
        root.geometry(f"{min(1540, root.winfo_screenwidth()-100)}x{min(900, root.winfo_screenheight()-110)}")
        root.minsize(970, 605)
        top = tk.Frame(root, bg=BG)
        top.pack(fill="x", padx=16, pady=12)
        label(top, "X2   /   示教回放", 16).pack(side="left", padx=(0, 24))
        button(top, "打开 MCAP", self.choose_file, True)
        button(top, "录制目录", self.choose_directory)
        button(top, "模拟示例", lambda: self.load(None))
        button(top, "数据检查", self.report)
        tk.Checkbutton(top, text="显示深度", variable=self.depth, command=self.redraw,
                       font=("Sans", 11), fg=TEXT, bg=BG, selectcolor=PANEL,
                       activebackground=BG, activeforeground=MINT).pack(side="right")
        self.status = label(root, "选择 MCAP 文件、录制目录，或打开模拟示例", color=MUTED)
        self.status.pack(fill="x", padx=20, pady=(0, 12))

        main = tk.Frame(root, bg=BG)
        main.pack(fill="both", expand=True, padx=12)
        for col in range(3):
            main.columnconfigure(col, weight=1, uniform="columns")
        for row in range(2):
            main.rowconfigure(row, weight=1, uniform="rows")
        self.cards = []
        for index, name in enumerate(("X2 关节姿态", *CAMERAS)):
            card = tk.Frame(main, bg=PANEL)
            card.grid(row=(index-1)//2 if index else 0, column=(index-1)%2+1 if index else 0,
                      rowspan=1 if index else 2, sticky="nsew", padx=5, pady=5)
            card.grid_propagate(False)
            card.rowconfigure(1, weight=1)
            card.columnconfigure(0, weight=1)
            title = label(card, name, 12)
            title.grid(row=0, column=0, sticky="ew", padx=12, pady=6)
            canvas = tk.Canvas(card, width=1, height=1, bg="#080e15", highlightthickness=0)
            canvas.grid(row=1, column=0, sticky="nsew")
            detail = label(card, "等待导入", 10, MUTED)
            detail.grid(row=2, column=0, sticky="ew", padx=12, pady=5)
            self.cards.append((title, canvas, detail))
        view = self.cards[0][1]
        view.bind("<Button-1>", self.start_rotate)
        view.bind("<B1-Motion>", self.rotate)
        view.bind("<Button-4>", lambda _: self.zoom(0.9))
        view.bind("<Button-5>", lambda _: self.zoom(1.1))
        view.bind("<Configure>", lambda _: self.redraw())
        self.grip = label(view.master, "左夹爪 —       右夹爪 —", 12, MINT)
        self.grip.grid(row=3, column=0, sticky="ew", padx=12, pady=(0, 8))

        self.timeline = tk.DoubleVar()
        self.slider = ttk.Scale(root, from_=0, to=1, variable=self.timeline, command=self.scrub)
        self.slider.pack(fill="x", padx=20, pady=10)
        self.slider.bind("<Button-1>", self.jump)
        self.slider.bind("<B1-Motion>", self.jump)
        controls = tk.Frame(root, bg=BG)
        controls.pack(fill="x", padx=14, pady=(0, 16))
        self.play = button(controls, "播放", self.toggle, True)
        button(controls, "上一帧", lambda: self.step(-1))
        button(controls, "下一帧", lambda: self.step(1))
        ttk.Combobox(controls, textvariable=self.speed, width=6, state="readonly",
                     values=("0.25×", "0.5×", "1×", "2×")).pack(side="left", padx=10)
        self.timer = label(controls, "00:00.000  /  00:00.000", 12)
        self.timer.pack(side="left", padx=8)
        label(controls, "空格 播放/暂停    ← → 逐帧    拖动模型旋转 · 滚轮缩放", 10, MUTED).pack(side="right")
        root.bind("<space>", lambda _: self.toggle())
        root.bind("<Left>", lambda _: self.step(-1))
        root.bind("<Right>", lambda _: self.step(1))
        root.after(20, self.tick)

    def choose_file(self):
        path = filedialog.askopenfilename(initialdir=self.directory, filetypes=[("MCAP", "*.mcap")])
        if path:
            self.load(Path(path))

    def choose_directory(self):
        path = filedialog.askdirectory(initialdir=self.directory)
        if path:
            self.load(Path(path))

    def load(self, path):
        if self.loading:
            return
        self.pause()
        self.status.configure(text="正在索引消息时间和通道…", fg=MUTED)
        if path is None:
            self.loading = self.pool.submit(lambda: Episode(demo_bag(self.temp)))
        else:
            self.directory = path.parent
            self.loading = self.pool.submit(Episode, path)

    def finish_load(self):
        task, self.loading = self.loading, None
        try:
            episode = task.result()
        except Exception as exc:
            self.status.configure(text="导入失败，保留上一次回放", fg=AMBER)
            messagebox.showerror("无法读取 MCAP", str(exc))
            return
        self.episode = episode
        self.frame = None
        self.slider.configure(to=max(episode.duration, 1e-6))
        self.seek(0)
        name = "模拟示例 · 合成画面与动作" if episode.path.parent == Path(self.temp) else str(episode.path)
        summary = f"缺少 {len(episode.missing)} 个必需话题" if episode.missing else "必需话题均有消息"
        self.status.configure(text=f"{name}     ·     {len(episode.times)} 个话题     ·     {summary}",
                              fg=AMBER if episode.missing else MINT)

    def redraw(self):
        self.dirty = True

    def start_rotate(self, event):
        self.last_mouse = event.x, event.y

    def rotate(self, event):
        if self.robot:
            camera = self.robot.camera
            camera.azimuth += (event.x - self.last_mouse[0]) * 0.5
            camera.elevation = max(-85, min(85, camera.elevation + (event.y - self.last_mouse[1]) * 0.5))
            self.redraw()
        self.start_rotate(event)

    def zoom(self, factor):
        if self.robot:
            camera = self.robot.camera
            camera.distance = max(0.4, min(4, camera.distance * factor))
            self.redraw()

    def pause(self):
        self.playing = False
        self.play.configure(text="播放")

    def toggle(self):
        if self.playing:
            self.pause()
        elif self.episode and not self.loading:
            if self.offset >= self.episode.duration:
                self.seek(0)
            self.playing = True
            self.play.configure(text="暂停")
            self.last_tick = time.monotonic()
        return "break"

    def seek(self, offset):
        self.offset = max(0, min(offset, self.episode.duration))
        self.timeline.set(self.offset)
        self.timer.configure(text=f"{clock(self.offset)}  /  {clock(self.episode.duration)}")
        self.redraw()

    def scrub(self, value):
        if self.episode:
            self.pause()
            self.seek(float(value))

    def jump(self, event):
        if self.episode:
            self.pause()
            ratio = (event.x - 8) / max(1, self.slider.winfo_width() - 16)
            self.seek(ratio * self.episode.duration)
        return "break"

    def step(self, direction):
        if not self.episode:
            return "break"
        self.pause()
        ep = self.episode
        stamps = next((ep.times[t] for t in (*RGB, JOINTS, STATE_TOPICS["arm"]) if t in ep.times), None)
        if stamps is None:
            self.seek(self.offset + direction * 0.1)
        else:
            target = ep.start + round(self.offset * SECOND)
            index = bisect_left(stamps, target) - 1 if direction < 0 else bisect_right(stamps, target)
            if 0 <= index < len(stamps):
                self.seek((stamps[index] - ep.start) / SECOND)
            else:
                self.seek(0 if direction < 0 else ep.duration)
        return "break"

    def display(self, positions, images, labels):
        title, canvas, detail = self.cards[0]
        arms = sum(name.startswith(("left_", "right_")) and
                   any(part in name for part in ("shoulder", "elbow", "wrist")) for name in positions)
        if self.robot and any(key in self.robot.addresses for key in positions):
            show_image(canvas, self.robot.render(positions))
        else:
            show_image(canvas, None, "加载三维模型…" if self.model else "缺少可用的关节状态")
        arm_topic = STATE_TOPICS["arm"]
        source = arm_topic if arm_topic in self.episode.times else JOINTS
        detail.configure(text=f"双臂 {arms}/14 关节   ·   {labels[source]}", fg=MINT if arms == 14 else AMBER)
        values = []
        for side, name in (("L", "左"), ("R", "右")):
            value = positions.get(side + "_claw_joint")
            percent = "—" if value is None else f"{-value:.0%}"
            values.append(f"{name}夹爪 {percent}")
        self.grip.configure(text="        ".join(values))
        for i, (image, status) in enumerate(images):
            title, canvas, detail = self.cards[i + 1]
            mode = "深度" if i and self.frame_depth else "RGB"
            title.configure(text=f"{CAMERAS[i]}   /   {mode}")
            show_image(canvas, image, status)
            size = f"{image.shape[1]} × {image.shape[0]}   ·   " if image is not None else ""
            detail.configure(text=size + status, fg=MUTED if image is not None else AMBER)

    def tick(self):
        try:
            if self.loading and self.loading.done():
                self.finish_load()
            if self.model and self.model.done():
                task, self.model = self.model, None
                self.robot = RobotView(task.result())
                self.redraw()
            now = time.monotonic()
            if self.playing:
                self.seek(self.offset + (now - self.last_tick) * float(self.speed.get()[:-1]))
                if self.offset >= self.episode.duration:
                    self.pause()
            self.last_tick = now
            if self.frame and self.frame.done():
                task, self.frame = self.frame, None
                if self.playing or not self.dirty:
                    self.display(*task.result())
            if self.dirty and self.episode and self.frame is None and not self.loading:
                self.dirty = False
                self.frame_depth = self.depth.get()
                self.frame = self.pool.submit(self.episode.snapshot, self.offset, self.frame_depth)
        except Exception as exc:
            self.pause()
            self.status.configure(text=f"回放异常 · {exc}", fg=AMBER)
        finally:
            self.root.after(25, self.tick)

    def report(self):
        if not self.episode:
            messagebox.showinfo("数据检查", "请先打开一条录制或模拟示例")
            return
        self.pause()
        window = tk.Toplevel(self.root)
        window.title("X2 · 数据检查")
        window.configure(bg=BG)
        label(window, "按录包时间统计 · 最大间隔仅计算相邻消息，缺少的话题标为橙色", color=MUTED).pack(pady=12)
        columns = ("话题", "消息数", "平均 Hz", "最大间隔 ms")
        table = ttk.Treeview(window, columns=columns, show="headings", height=20)
        for column, width in zip(columns, (580, 90, 100, 140)):
            table.heading(column, text=column)
            table.column(column, width=width, anchor="w" if column == "话题" else "center")
        table.tag_configure("missing", foreground="#b34b00")
        for topic in dict.fromkeys((*REQUIRED_TOPICS, *self.episode.times)):
            stamps = self.episode.times.get(topic, ())
            rate = gap = "—"
            if len(stamps) > 1 and stamps[-1] > stamps[0]:
                rate = f"{(len(stamps)-1)*SECOND/(stamps[-1]-stamps[0]):.2f}"
                gap = f"{max(b-a for a,b in zip(stamps, stamps[1:])) / 1e6:.1f}"
            table.insert("", "end", values=(topic, len(stamps), rate, gap),
                         tags=() if stamps else ("missing",))
        scroll = ttk.Scrollbar(window, command=table.yview)
        table.configure(yscrollcommand=scroll.set)
        scroll.pack(side="right", fill="y")
        table.pack(fill="both", expand=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path, nargs="?")
    parser.add_argument("--demo", action="store_true")
    args = parser.parse_args()
    cv2.setNumThreads(1)
    root = tk.Tk()
    with TemporaryDirectory(prefix="x2-offline-") as temp:
        player = Player(root, temp)
        if args.demo or args.path:
            player.load(args.path)
        try:
            root.mainloop()
        finally:
            player.pool.shutdown(cancel_futures=True)
            if player.robot:
                player.robot.renderer.close()


if __name__ == "__main__":
    main()
