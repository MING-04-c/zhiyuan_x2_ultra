"""Review a stereo target and plan or execute a wrist observation pose."""

import base64
import io
import json
import subprocess
import threading
import tkinter as tk
import time
from datetime import datetime
from pathlib import Path
from queue import Queue
from tkinter import filedialog, ttk

from refine_target import check_snack_extent
from pick_sequence import sequence, wrist_sample
from wrist_mount import wrist_from_optical

import cv2
import numpy as np
from grasp_geometry import camera, candidate, project, rigid, scene_points

BG = "#15212a"
STEREO_SOURCE = "头前双目"


def example():
    h, w = 420, 640
    k = np.array([[570.0, 0, 320], [0, 570.0, 210], [0, 0, 1]])
    bgr = np.full((h, w, 3), (56, 49, 44), np.uint8)
    depth = np.full((h, w), 0.85, np.float32)
    instances = []
    for i, (x, y, slope, color) in enumerate(
        [(94, 115, 0.38, (65, 152, 208)), (387, 168, -0.45, (160, 143, 75))]
    ):
        mask = np.zeros((h, w), np.uint8)
        mask[y : y + 110, x : x + 155] = 1
        v, u = np.nonzero(mask)
        depth[v, u] = 0.55 / (1 - slope * (u - 320) / 570)
        bgr[v, u] = color
        cv2.putText(bgr, f"BOX {i + 1}", (x + 19, y + 62), 0, 0.9, (30, 35, 40), 2)
        instances.append((f"示例盒 {i + 1}", 1.0, mask))
    return {
        "bgr": bgr,
        "depth_m": depth,
        "K": k,
        "rgb_ns": 1,
        "depth_ns": 1,
        "frame_id": "demo_optical",
    }, instances


def validated(data):
    image, depth = data["bgr"], data["depth_m"]
    if (
        image.dtype != np.uint8
        or image.ndim != 3
        or image.shape[2] != 3
        or depth.shape != image.shape[:2]
        or depth.dtype.kind != "f"
    ):
        raise ValueError("需要去畸变 BGR 原图及配准到同一网格的浮点深度数组 depth_m（输入单位 m）")
    data["K"] = camera(data["K"], depth.shape)
    for name in ("rgb_ns", "depth_ns"):
        stamp = np.asarray(data[name])
        if stamp.shape or stamp.dtype.kind not in "iu" or int(stamp) <= 0:
            raise ValueError("无有效采集时间戳")
        data[name] = int(stamp)
    if abs(data["rgb_ns"] - data["depth_ns"]) > 20_000_000:
        raise ValueError("彩色与深度时间差超过 20 ms")
    data["frame_id"] = str(data["frame_id"])
    if not data["frame_id"]:
        raise ValueError("缺少相机坐标系名称")
    for key in data:
        if key.startswith("torso_from_"):
            data[key] = rigid(data[key])
    return data


def load_frame(source):
    with np.load(source, allow_pickle=False) as archive:
        return validated({k: archive[k] for k in archive.files})


def head_snapshot(prepare_urs=False, require_odom=False):
    script = Path(__file__).with_name("stereo_capture.py")
    in_container = Path("/.dockerenv").exists()
    target = (
        str(script)
        if in_container
        else "/workspace/src/x2_pick_place/tools/stereo_capture.py"
    )
    cmd = [
        "bash",
        "-c",
        'source /opt/ros/humble/setup.bash && source /workspace/aimdk/install/local_setup.bash && exec python3 "$@"',
        "capture",
        target,
    ]
    if require_odom:
        cmd.append("--require-odom")
    if prepare_urs:
        cmd.append("--prepare-urs")
    if not in_container:
        cmd = ["docker", "exec", "x2-sim", *cmd]
    run = subprocess.run(cmd, capture_output=True, timeout=30, check=False)
    if run.returncode:
        raise ValueError(
            run.stderr.decode(errors="replace").strip()[-350:] or "头部取帧失败"
        )
    payload = next(
        (s[8:] for s in run.stdout.splitlines() if s.startswith(b"X2_RGBD ")), None
    )
    if not payload:
        raise ValueError("未收到前视双目视差帧")
    return load_frame(io.BytesIO(base64.b64decode(payload)))


class GraspPreview:
    def __init__(self, window, detector, *, execute=False, wrist_frame=None, diagnostics=None, metric_frame=None, head_detector=None, head_health=None, stereo_frame=None):
        self.window, self.detector = window, detector
        self.stereo_frame = stereo_frame
        self.head_health = head_health
        self.head_token = None
        self.head_interrupted = False
        self.head_detector = head_detector
        self.metric_frame = metric_frame
        self.execute = execute
        self.wrist_frame, self.diagnostics = wrist_frame, diagnostics
        self.moving = False
        self.execute_key = None
        self.executed_stamp = None
        self.motion_process = None
        self.motion_stage = ""
        self.motion_stop = threading.Event()
        self.motion_lock = threading.Lock()
        self.window.bind("<Escape>", self.stop_motion)
        self.window.bind("<Destroy>", self.stop_motion)
        self.data = None
        self.items = []
        self.selected = None
        self.report = None
        self.busy = False
        self.plan_key = self.plan_result = None
        self.result = Queue()
        window.title("X2 · 抓取位姿预览")
        bar = ttk.Frame(window, padding=8)
        bar.pack(fill="x")
        for title, callback in (
            ("双目取帧", lambda: self.start(STEREO_SOURCE, lambda: head_snapshot(prepare_urs=execute and metric_frame is None, require_odom=metric_frame is not None))),
            ("打开 RGB-D", self.open_file),
            ("几何示例", self.demo),
            ("保存复核结果", self.save),
        ):
            ttk.Button(bar, text=title, command=callback).pack(side="left", padx=3)
        if execute:
            ttk.Button(bar, text="停止发送", command=self.stop_motion).pack(side="left", padx=3)
        thickness_controls = ttk.Frame(bar)
        ttk.Label(thickness_controls, text="盒厚 mm").pack(side="left")
        self.thickness = tk.StringVar(value="40")
        ttk.Entry(thickness_controls, width=6, textvariable=self.thickness).pack(side="left")
        self.thickness.trace_add("write", lambda *_: self.draw())
        self.observation = tk.BooleanVar(value=True)
        def toggle_observation():
            if self.observation.get():
                thickness_controls.pack_forget()
            else:
                thickness_controls.pack(side="left", padx=4)
            self.draw()

        toggle = ttk.Checkbutton(bar, text="腕部观察点", variable=self.observation, command=toggle_observation)
        toggle.pack(side="left")
        if execute:
            toggle.state(["disabled"])
        self.wrist_side = tk.StringVar(value="right")
        self.side_menu = ttk.OptionMenu(
            bar, self.wrist_side, "right", "left", "right", command=lambda _: self.draw(),
        )
        self.side_menu.pack(side="left")
        self.canvas = tk.Canvas(
            window,
            width=min(840, window.winfo_screenwidth() - 80),
            height=min(470, max(220, window.winfo_screenheight() - 260)),
            bg=BG,
            highlightthickness=0,
        )
        self.canvas.pack(fill="both", expand=True)
        self.canvas.bind("<Button-1>", self.click)
        self.canvas.bind("<Configure>", lambda _: self.draw())
        self.status = tk.StringVar()
        ttk.Label(
            window, textvariable=self.status, padding=8, justify="left", wraplength=780
        ).pack(fill="x")
        self.demo()

    def observe(self, data, mask, image, lines):
        # Choose an interior sample that actually has registered metric depth.
        depth = data["depth_m"]
        try:
            check_snack_extent(mask, depth, data["K"])
        except ValueError as exc:
            self.report.update(status="rejected_extent", rejected=str(exc))
            lines.append(str(exc))
            return
        interior = cv2.erode(mask.astype(np.uint8), np.ones((5, 5), np.uint8))
        valid = (interior > 0) & np.isfinite(depth) & (depth > 0)
        if valid.sum() < 50 or valid.sum() < 0.5 * np.count_nonzero(interior):
            lines.append("轮廓内有效深度不足，请调整物品位置后重新取帧")
            self.report["status"] = "insufficient_depth"
            return
        distance = cv2.distanceTransform(np.pad(valid.astype(np.uint8), 1), cv2.DIST_L2, 5)[1:-1, 1:-1]
        v, u = np.unravel_index(np.argmax(distance), depth.shape)
        if distance[v, u] < 4:
            lines.append("轮廓内缺少连续深度区域，请重新取帧")
            self.report["status"] = "insufficient_depth"
            return
        z = np.median(depth[v-2:v+3, u-2:u+3])
        point = np.linalg.solve(data["K"], [u, v, 1]) * z
        cv2.drawMarker(image, (int(u), int(v)), (0, 220, 255), cv2.MARKER_CROSS, 22, 2)
        self.report.update(status="camera_target", observation_camera_m=point.tolist())
        lines.append("黄十字为腕相机要看向的表面点。请核对它落在零食上。")
        t = data.get("torso_from_camera")
        if t is None:
            lines.append("缺少头部到躯干 TF，请重新取帧")
            return
        target = t[:3, :3] @ point + t[:3, 3]
        self.report.update(status="torso_target", observation_torso_m=target.tolist())
        lines.append("观察目标 torso_link XYZ（mm） " + "  ".join(f"{x*1000:+.0f}" for x in target))
        side = self.wrist_side.get()
        camera = data.get(f"torso_from_{side}_wrist_camera")
        if camera is None:
            wrist = data.get(f"torso_from_{side}_wrist")
            if wrist is None:
                lines.append("缺少该帧的腕关节 TF，无法换算观察目标")
                return
            camera = wrist @ wrist_from_optical()
            self.report["wrist_transform_source"] = "mount_sketch_145mm_25deg"
            lines.append("腕坐标使用 145 mm / 25° 安装估计")
        else:
            self.report["wrist_transform_source"] = "camera_tf"
        ray = camera[:3, :3].T @ (target - camera[:3, 3])
        self.report.update(wrist_side=side, target_in_wrist_camera_m=ray.tolist())
        lines.append("目标在腕相机光学系 XYZ（mm） " + "  ".join(f"{x*1000:+.0f}" for x in ray))

    def record_alignment(self, stop):
        directory = self.diagnostics.path.parent / f"alignment_{datetime.now():%Y%m%d_%H%M%S_%f}"
        start = time.monotonic()
        previous = None
        count = 0
        try:
            directory.mkdir()
            while True:
                sample = self.stereo_frame()
                if sample is not None:
                    received, stereo = sample
                    if received != previous and time.monotonic() - received < .5:
                        left = stereo[:, :stereo.shape[1] // 2]
                        path = directory / f"{count:04d}_{(received-start)*1000:+08.0f}ms.jpg"
                        if not cv2.imwrite(str(path), left):
                            raise OSError(f"写入失败 {path}")
                        previous = received
                        count += 1
                if stop.wait(.25):
                    break
            self.log("对位画面", f"{count} 帧 · {directory}")
        except (OSError, cv2.error) as exc:
            self.log("对位画面保存失败", str(exc))

    def head_valid(self):
        return self.head_health is None or (
            self.head_token is not None and self.head_token == self.head_health.token())

    def stop_motion(self, event=None):
        if event is not None and event.widget != self.window and event.type == tk.EventType.Destroy:
            return
        if event is None or self.moving:
            self.motion_stop.set()
            with self.motion_lock:
                process = self.motion_process
                if process is not None and process.poll() is None:
                    try:
                        process.terminate()
                    except ProcessLookupError:
                        pass
        return "break"

    def log(self, event, detail):
        if self.diagnostics is not None:
            self.diagnostics.record("腕部观察", event, detail, deduplicate=False)

    def plan_selected(self):
        report = self.report or {}
        if self.source != STEREO_SOURCE or "observation_torso_m" not in report or not self.observation.get():
            self.plan_key = self.plan_result = None
            return
        key = (self.data["rgb_ns"], self.selected, self.wrist_side.get())
        if self.plan_key == key:
            return
        self.plan_key, self.plan_result = key, None
        side = self.wrist_side.get()
        execute = self.execute and self.execute_key == key
        self.execute_key = None
        request = dict(side=side, target=report["observation_torso_m"], stamp_ns=int(key[0]))
        camera = self.data.get(f"torso_from_{side}_wrist_camera")
        wrist = self.data.get(f"torso_from_{side}_wrist")
        if camera is not None and wrist is not None:
            request["wrist_camera"] = np.linalg.solve(wrist, camera).tolist()
        elif wrist is None:
            self.plan_result = {"error": "缺少同帧腕关节 TF"}
            self.log("规划失败", f"{side} 缺少同帧腕关节 TF")
            return
        request["captured_wrist"] = wrist.tolist()
        data = self.data
        result_queue = Queue()
        self.motion_stage = ""
        def stage_log(event, detail):
            if event == "阶段":
                self.motion_stage = detail
            self.log(event, detail)
        script = Path(__file__).with_name("plan_wrist_observation.py")
        self.moving = execute
        if execute:
            self.executed_stamp = key[0]
            self.motion_stop.clear()
            self.side_menu.state(["disabled"])
        target_mm = "  ".join(f"{x*1000:+.0f}" for x in request["target"])
        self.log("开始执行" if execute else "开始规划", f"{side} {report.get('label')} · torso_link XYZ（mm） {target_mm}")

        def check_stop():
            if execute and (self.head_interrupted or not self.head_valid()):
                raise ValueError("头部双目中断，本轮已停止；恢复后请重新取帧并点选")
            if execute and self.motion_stop.is_set():
                raise ValueError("操作员已停止发送")

        def run(filename, payload, flags):
            cmd = [
                "bash", "-c",
                'source /opt/ros/humble/setup.bash && source /workspace/aimdk/install/local_setup.bash && exec python3 "$@"',
                "plan", str(script.with_name(filename)),
            ]
            cmd.extend(flags)
            check_stop()
            process = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                       stderr=subprocess.PIPE, text=True)
            recording_stop = threading.Event()
            recorder = None
            try:
                if filename == "align_base.py" and self.stereo_frame and self.diagnostics:
                    recorder = threading.Thread(target=self.record_alignment, args=(recording_stop,), daemon=True)
                    recorder.start()
                if execute:
                    with self.motion_lock:
                        self.motion_process = process
                        if self.motion_stop.is_set():
                            process.terminate()
                stdout, stderr = process.communicate(json.dumps(payload), timeout=105 if execute else 30)
            except subprocess.TimeoutExpired:
                process.terminate()
                try:
                    process.communicate(timeout=12)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.communicate()
                raise ValueError("观察流程超时，已停止")
            finally:
                if execute:
                    with self.motion_lock:
                        self.motion_process = None
                if recorder:
                    recording_stop.set()
                    recorder.join()
            check_stop()
            if process.returncode:
                raise ValueError(stderr.strip().splitlines()[-1] if stderr.strip() else "观察程序已停止")
            return json.loads(stdout.strip().splitlines()[-1])

        def work():
            view = None
            try:
                request["scene_m"] = scene_points(data).round(4).tolist()
                if execute and self.metric_frame is not None:
                    result, view = sequence(
                        data, request, report["label"], self.detector, lambda: head_snapshot(require_odom=True), run,
                        lambda side, frame: wrist_sample(self.metric_frame, side, frame, check_stop),
                        check_stop, stage_log, detect_head=self.head_detector)
                else:
                    result = run(script.name, request, ["--execute"] if execute else [])
                if result.get("status") == "arrived":
                    result["arrived_monotonic"] = time.monotonic()
            except Exception as exc:
                result = {"error": str(exc), "stage": self.motion_stage}
            result_queue.put((result, view))

        def poll():
            if self.plan_key != key:
                return
            if execute and not self.head_valid() and not self.head_interrupted:
                self.head_interrupted = True
                self.stop_motion()
                self.log("断流保护", "中止当前动作，等待重新取帧")
            if result_queue.empty():
                if execute and self.motion_stage:
                    self.status.set(self.motion_stage + " · Esc 停止发送")
                self.window.after(100, poll)
                return
            self.plan_result, view = result_queue.get()
            self.moving = False
            if execute:
                self.side_menu.state(["!disabled"])
            self.log("结果", json.dumps(self.plan_result, ensure_ascii=False))
            self.draw()
            if view is not None:
                self.wrist_dialog(key[2], view, self.plan_result.get("wrist_message", "已关联所选零食 · 绿色轮廓"))
            if self.plan_result.get("status") == "arrived" and self.wrist_frame is not None:
                self.show_wrist(key, self.plan_result["arrived_monotonic"])

        threading.Thread(target=work, daemon=True).start()
        self.window.after(100, poll)

    def show_wrist(self, key, arrived):
        if self.plan_key != key:
            return
        frame = self.wrist_frame(key[2])
        if not frame or frame[0] <= arrived:
            if time.monotonic() - arrived < 4:
                self.window.after(100, lambda: self.show_wrist(key, arrived))
            else:
                self.status.set(self.status.get() + "\n到位后未收到同侧腕图，入镜尚未确认。")
                self.log("腕部画面", f"{key[2]} 到位后未取到新图")
            return
        view = frame[1].copy()
        self.log("腕部画面", f"{key[2]} 已收到到位后的新图")
        result = Queue()

        def infer():
            try:
                result.put((list(self.detector(view)), None))
            except Exception as exc:
                result.put(([], str(exc)))

        def render():
            if self.plan_key != key:
                return
            if result.empty():
                self.window.after(75, render)
                return
            instances, error = result.get()
            target = (self.report or {}).get("label", "").split(" · ")[0]
            matches = [(name, score, mask) for name, score, mask in instances
                       if name.split(" · ")[0] == target]
            for _, _, mask in matches:
                contours, _ = cv2.findContours(mask, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)
                cv2.drawContours(view, contours, -1, (70, 220, 140), 2)
            text = "腕图检出同类别，待核对是否为同一件零食" if len(matches) == 1 else (
                "腕图检出多个同类别，待核对目标" if matches else "腕图未检出所选类别，请查看原图"
            )
            if error:
                text = "腕图识别失败 · " + error
            self.log("腕部复识别", text)
            self.wrist_dialog(key[2], view, text)

        threading.Thread(target=infer, daemon=True).start()
        self.window.after(75, render)

    def wrist_dialog(self, side, view, text):
        dialog = tk.Toplevel(self.window)
        dialog.title(("左" if side == "left" else "右") + "腕 · 到位画面")
        height, width = view.shape[:2]
        scale = min(1., 640/width, 500/height)
        width, height = max(1, round(width*scale)), max(1, round(height*scale))
        rgb = cv2.cvtColor(cv2.resize(view, (width, height)), cv2.COLOR_BGR2RGB)
        photo = tk.PhotoImage(
            master=dialog, data=f"P6\n{width} {height}\n255\n".encode() + rgb.tobytes(), format="PPM",
        )
        label = ttk.Label(dialog, image=photo)
        label.image = photo
        label.pack()
        ttk.Label(dialog, text=text, padding=8).pack()

    def demo(self):
        if self.busy or self.moving:
            return
        self.data, self.items = example()
        self.source = "合成示例（预置轮廓）"
        self.selected = self.report = None
        self.draw()

    def open_file(self):
        if self.busy or self.moving:
            return
        path = filedialog.askopenfilename(
            parent=self.window, filetypes=[("已配准 RGB-D", "*.npz")]
        )
        if path:
            self.start(str(path), lambda: load_frame(path))

    def start(self, name, loader):
        if self.busy or self.moving:
            return
        self.busy = True
        self.head_interrupted = False
        self.head_token = self.head_health.token() if self.head_health else None
        self.plan_key = self.plan_result = self.execute_key = None
        self.data, self.selected, self.report = None, None, None
        self.canvas.delete("all")
        self.status.set("正在取帧并识别目标…")

        def work():
            try:
                if name == STEREO_SOURCE and self.head_health and self.head_token is None:
                    deadline = time.monotonic()+10
                    while self.head_token is None and time.monotonic()<deadline:
                        time.sleep(.1)
                        self.head_token = self.head_health.token()
                    if self.head_token is None:
                        raise ValueError("头部双目仍未恢复，请查看主窗口双目面板")
                data = loader()
                is_stereo = name == STEREO_SOURCE or data.get("frame_id") == "stereo_head_front_rectified"
                items = (self.head_detector(data) if self.head_detector and is_stereo
                         and "torso_from_camera" in data else self.detector(data["bgr"]))
                self.result.put((data, items, None))
            except Exception as exc:  # noqa: BLE001 -- surface decoder and inference errors to Tk
                self.result.put((None, [], str(exc)))

        def poll():
            if self.result.empty():
                self.window.after(60, poll)
                return
            self.data, self.items, error = self.result.get()
            self.busy = False
            self.source = name
            if error:
                self.log("取帧失败", error)
                self.status.set("无法预览 · " + error)
            else:
                self.draw()

        threading.Thread(target=work, daemon=True).start()
        self.window.after(60, poll)

    def click(self, event):
        if self.moving or self.data is None or not hasattr(self, "viewbox"):
            return
        x, y, w, h = self.viewbox
        if not (x <= event.x < x + w and y <= event.y < y + h):
            return
        ih, iw = self.data["depth_m"].shape
        u, v = int((event.x - x) * iw / w), int((event.y - y) * ih / h)
        self.selected = next(
            (i for i, (_, _, m) in enumerate(self.items) if m[v, u]), None
        )
        if self.execute and self.selected is not None and self.source == STEREO_SOURCE:
            if not self.head_valid():
                self.status.set("本帧已经历头部断流，请等双目恢复后重新取帧")
                return
            if self.executed_stamp == self.data["rgb_ns"]:
                self.status.set("本帧已尝试过观察动作，请重新双目取帧。")
                return
            key = (self.data["rgb_ns"], self.selected, self.wrist_side.get())
            if self.plan_key == key:
                self.plan_key = None
            self.execute_key = key
        self.draw()

    def draw(self):
        if self.data is None:
            return
        data = self.data
        image = data["bgr"].copy()
        for x0, y0, x1, y1 in data.get("head_regions_px", ()):
            cv2.rectangle(image, (x0,y0), (x1-1,y1-1), (115,105,85), 1)
        for i, (_, _, mask) in enumerate(self.items):
            outlines = cv2.findContours(
                mask, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE
            )[0]
            cv2.drawContours(
                image,
                outlines,
                -1,
                (70, 220, 140) if i == self.selected else (210, 176, 100),
                2,
            )
        gap = abs(data["rgb_ns"] - data["depth_ns"]) / 1e6
        pair = "左右目" if self.source == STEREO_SOURCE else "彩色与深度"
        lines = [f"{self.source}   ·   {pair}时间差 {gap:.2f} ms   ·   {len(self.items)} 个实例"]
        if "head_regions_px" in data:
            lines.append(f"头部操作区 · {len(data['head_regions_px'])} 个局部视窗" if len(data["head_regions_px"])
                         else "当前操作区没有足够的双目深度，请重新取帧")
        if self.execute and self.source == STEREO_SOURCE:
            lines.append("选腕后点击零食 · 自动对位、抬手、腕部复定位 · Esc 停止发送" if self.metric_frame else "执行模式 · 选腕后点击目标启动抬手 · Esc 停止发送")
        self.report = {
            "source": self.source,
            "frame_id": str(data["frame_id"]),
            "rgb_ns": int(data["rgb_ns"]),
            "depth_ns": int(data["depth_ns"]),
        }
        if self.selected is None:
            self.report["status"] = (
                "awaiting_selection" if self.items else "no_detection"
            )
            lines.append(
                ("点击零食轮廓，查看腕部观察点。" if self.observation.get() else "点击完整可见的硬纸盒轮廓，输入实测盒厚。")
                if self.items
                else "未检出目标，请调整视角或识别类别。"
            )
        else:
            name, score, mask = self.items[self.selected]
            self.report.update(label=name, score=float(score))
            lines.append(f"所选类别 {name} · 置信度 {float(score):.0%}")
            if self.observation.get():
                self.observe(data, mask, image, lines)
            else:
                try:
                    mm = float(self.thickness.get() or "nan")
                    pose = candidate(mask, data["depth_m"], data["K"], mm)
                    center, n, axis = (
                        pose[key] for key in ("center", "approach", "closing")
                    )
                    k = data["K"]
                    pixel = project(center, k)
                    start = project(pose["surface"] - 0.06 * n, k)
                    span = axis * pose["width_m"] / 2
                    cv2.line(
                        image,
                        project(center - span, k),
                        project(center + span, k),
                        (255, 200, 50),
                        3,
                    )
                    cv2.arrowedLine(image, start, pixel, (40, 160, 255), 3, tipLength=0.23)
                    cv2.drawMarker(image, pixel, (45, 245, 115), cv2.MARKER_CROSS, 19, 2)
                    if np.linalg.norm(np.subtract(start, pixel)) < 6:
                        cv2.circle(image, pixel, 13, (40, 160, 255), 2)
                    self.report.update(
                        thickness_mm=mm,
                        **{key: np.asarray(val).tolist() for key, val in pose.items()},
                    )
                    lines.append(
                        f"{name}   ·   绿十字为夹爪中心，蓝线为夹合轴，橙箭头为接近方向（圆环表示近轴向）"
                    )

                    def xyz(p):
                        return "  ".join(f"{v:+.0f}" for v in p * 1000)

                    lines.append(
                        f"相机 XYZ（mm） {xyz(center)}   ·   有效深度 {pose['valid_fraction']:.0%}   ·   平面内点 {pose['inlier_fraction']:.0%}"
                    )
                    if "torso_from_camera" in data:
                        t = data["torso_from_camera"]
                        torso = t[:3, :3] @ center + t[:3, 3]
                        self.report.update(
                            torso_center_m=torso.tolist(),
                            torso_approach=(t[:3, :3] @ n).tolist(),
                            torso_closing=(t[:3, :3] @ axis).tolist(),
                        )
                        lines.append("torso_link XYZ（mm） " + xyz(torso))
                        for side, title in (("left", "左"), ("right", "右")):
                            camera_pose = data.get(f"torso_from_{side}_wrist_camera")
                            if camera_pose is not None:
                                dz = float(torso[2] - camera_pose[2, 3])
                                self.report[f"{side}_camera_delta_z_m"] = dz
                                lines.append(f"{title}腕相机与目标等高所需 ΔZ {dz * 1000:+.0f} mm（躯干系）")
                            elif f"torso_from_{side}_wrist" in data:
                                wrist_z = float(data[f"torso_from_{side}_wrist"][2, 3])
                                self.report[f"{side}_wrist_roll_z_m"] = wrist_z
                                lines.append(f"{title}腕关节 Z {wrist_z * 1000:+.0f} mm，缺少腕相机外参")
                    else:
                        lines.append("缺少拍摄时刻的相机到躯干外参，仅显示相机系候选。")
                except (ValueError, cv2.error, np.linalg.LinAlgError) as exc:
                    self.report["rejected"] = str(exc)
                    lines.append("无法生成候选 · " + str(exc))
        self.plan_selected()
        if self.plan_key is not None:
            if self.plan_result is None:
                lines.append("正在检查路径并执行观察位…" if self.moving else "正在用关节反馈检查观察位和路径…")
            elif "error" in self.plan_result:
                error = self.plan_result["error"]
                lines.append(error if error.startswith("观察轨迹执行中止") else "观察流程失败 · " + error)
            else:
                self.report["observation_plan"] = self.plan_result
                mm = np.asarray(self.plan_result["expected_optical_m"])*1000
                info = self.plan_result
                if info.get("status") == "localized":
                    xyz = "  ".join(f"{x*1000:+.0f}" for x in info["torso_xyz_m"])
                    delta = "  ".join(f"{x*1000:+.0f}" for x in info["correction_m"])
                    lines.append(f"腕测相对头测修正 XYZ（mm） {delta}")
                    lines.append(f"腕部已复定位 · torso_link XYZ（mm） {xyz} · {info['wrist_transform_source']}")
                    grasp = info.get("grasp_candidate")
                    if grasp:
                        point = "  ".join(f"{x*1000:+.0f}" for x in grasp["contact_surface_m"])
                        lines.append(f"抓取候选接触面 torso_link XYZ（mm） {point} · 黄十字")
                        lines.append("橙箭头为相机侧接近方向，蓝线为图像水平方向夹合候选；需人工复核")
                if "wrist_message" in info:
                    lines.append(info["wrist_message"])
                state = "关节反馈已到位" if info.get("status") in ("arrived", "localized", "wrist_rgb_review") else "观察位规划完成（只读）"
                lines.append(f"{state} · 运控反馈 {info['robot_mode']} {info['robot_status']} · "
                             f"路径已检查 {info['path_samples']} 个姿态 · 预计腕相机 XYZ（mm） " +
                             "  ".join(f"{x:+.0f}" for x in mm))
        self.overlay = image
        h, w = image.shape[:2]
        cw, ch = max(2, self.canvas.winfo_width()), max(2, self.canvas.winfo_height())
        scale = min(cw / w, ch / h)
        dw, dh = max(1, round(w * scale)), max(1, round(h * scale))
        self.viewbox = ((cw - dw) // 2, (ch - dh) // 2, dw, dh)
        rgb = cv2.cvtColor(cv2.resize(image, (dw, dh)), cv2.COLOR_BGR2RGB)
        self.photo = tk.PhotoImage(
            master=self.window,
            data=f"P6\n{dw} {dh}\n255\n".encode() + rgb.tobytes(),
            format="PPM",
        )
        self.canvas.delete("all")
        self.canvas.create_image(*self.viewbox[:2], image=self.photo, anchor="nw")
        self.status.set("\n".join(lines))

    def save(self):
        if not self.report:
            return
        parent = filedialog.askdirectory(parent=self.window)
        if not parent:
            return
        folder = Path(parent) / datetime.now().strftime("grasp_%Y%m%d_%H%M%S_%f")
        try:
            folder.mkdir()
            np.savez_compressed(folder / "frame.npz", **self.data)
            if not cv2.imwrite(str(folder / "overlay.png"), self.overlay):
                raise OSError("预览图片写入失败")
            (folder / "candidate.json").write_text(
                json.dumps(self.report, ensure_ascii=False, indent=2)
            )
            self.status.set(self.status.get() + "\n已保存 " + str(folder))
        except (OSError, ValueError) as exc:
            self.status.set("保存失败 · " + str(exc))
