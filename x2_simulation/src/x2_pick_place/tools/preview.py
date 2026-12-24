"""Desktop preview for color and depth streams."""

import argparse
import base64
import json
import logging
from logging.handlers import RotatingFileHandler
import os
import shlex
import signal
import subprocess
import sys
import threading
import time
import tkinter as tk
from collections import deque
from datetime import datetime
from pathlib import Path
from tkinter import filedialog

import cv2
import numpy as np
from head_health import HeadHealth
from head_regions import head_regions, segment_regions
from pick_sequence import decode_metric
from grasp_preview import GraspPreview
from label_snacks import review
from x2_wrist_cameras.snapshot import CAMERAS

ROOT = Path(__file__).resolve().parents[3]
COMMUNITY_MODELS = Path(os.environ.get("X2_MODEL_CACHE", Path.home() / ".cache/x2_grasp"))
HEAD = {
    "正前方 RGB": "rgb_head_front_center",
    "双目左": "stereo_head_front_left",
    "双目右": "stereo_head_front_right",
}
DEPTH_COLOR = "rgbd_head_front"
STEREO_COLOR = "stereo_head_front"
SOURCES = {
    "head": "头部 RGB",
    "depth_color": "头部深度相机 RGB",
    "left": "左腕 RGB",
    "right": "右腕 RGB",
    "stereo": "头部前视双目",
    "head_depth": "头部深度",
    "left_depth": "左腕深度",
    "right_depth": "右腕深度",
}
DEPTH_SOURCES = {"head_depth", "left_depth", "right_depth"}
WRIST_STREAMS = {
    (serial, kind): f"{side}_depth" if kind == "depth" else side
    for side, serial in CAMERAS.items()
    for kind in ("color", "depth")
}
BG, PANEL, TEXT, GREEN = "#101820", "#1d2a36", "#eef4fa", "#63e6b4"
FRAME_TIMEOUT = 3.0
RECORD_TOPICS = (
    "/aima/teleop_bridge/vr_data",
    "/aima/hal/joint/arm/state",
    "/aima/hal/joint/arm/command",
    "/aima/hal/joint/hand/state",
    "/aima/hal/joint/hand/command",
    "/aima/hal/joint/head/state",
    "/aima/hal/joint/waist/state",
    "/joint_states",
    "/tf",
    "/tf_static",
    "/aima/hal/sensor/rgb_head_front_center/rgb_image/compressed",
    "/aima/hal/sensor/rgb_head_front_center/camera_info",
    "/aima/hal/sensor/rgbd_head_front/rgb_image/compressed",
    "/aima/hal/sensor/rgbd_head_front/depth_image",
    "/aima/hal/sensor/rgbd_head_front/rgb_camera_info",
    "/aima/hal/sensor/rgbd_head_front/depth_camera_info",
    "/aima/hal/sensor/rgbd_wrist_left/rgb_image/compressed",
    "/aima/hal/sensor/rgbd_wrist_left/depth_image",
    "/aima/hal/sensor/rgbd_wrist_right/rgb_image/compressed",
    "/aima/hal/sensor/rgbd_wrist_right/depth_image",
)


def record_rate(updates, now):
    updates.append(now)
    if len(updates) < 2:
        return 0.0
    return (len(updates) - 1) / max(now - updates[0], 0.001)


def open_session(path, options, device):
    import onnxruntime as ort
    cuda = "CUDAExecutionProvider"
    cpu = "CPUExecutionProvider"
    if device != "cpu" and cuda in ort.get_available_providers():
        try:
            ort.preload_dlls()
            session = ort.InferenceSession(
                str(path), options, providers=[
                    (cuda, {"cudnn_conv_algo_search": "HEURISTIC"}),
                    cpu,
                ],
            )
            if cuda in session.get_providers():
                return session
            print("CUDA 初始化失败，检查 NVIDIA 驱动和 CUDA/cuDNN 运行库", flush=True)
            if device == "auto":
                return session
        except (OSError, RuntimeError) as exc:
            print(f"CUDA 初始化失败：{exc}", flush=True)
    if device == "cuda":
        raise RuntimeError("CUDA 不可用，请检查容器 GPU 和 ONNX Runtime GPU 依赖")
    return ort.InferenceSession(str(path), options, providers=[cpu])


def decode_camera_frame(item, side):
    depth = side in DEPTH_SOURCES
    data = base64.b64decode(item["png" if depth else "jpeg"], validate=True)
    if not depth and data.startswith(b"\xff\xd8") and b"\xff\xd9" not in data:
        raise ValueError("JPEG 帧不完整")
    image = cv2.imdecode(np.frombuffer(data, np.uint8),
                         cv2.IMREAD_UNCHANGED if depth else cv2.IMREAD_COLOR)
    if image is None or (depth and (image.ndim != 2 or image.dtype != np.uint16)):
        raise ValueError("图像格式异常")
    return image


class PreviewDiagnostics:
    def __init__(self, directory):
        self.path = directory / f"preview_{datetime.now():%Y%m%d_%H%M%S}_{os.getpid()}.log"
        self.logger = logging.getLogger(f"x2.preview.{os.getpid()}")
        self.logger.setLevel(logging.INFO)
        self.logger.propagate = False
        self.states = {}
        self.lock = threading.Lock()
        self.history = deque(maxlen=80)
        self.file_error = None
        try:
            directory.mkdir(parents=True, exist_ok=True)
            handler = RotatingFileHandler(self.path, maxBytes=2_000_000, backupCount=2, encoding="utf-8")
            self.logger.addHandler(handler)
        except OSError as exc:
            self.file_error = str(exc)
        self.record("预览", "启动", "实时相机诊断已启动")

    def record(self, side, kind, detail, *, deduplicate=True):
        with self.lock:
            key = (side, kind)
            if deduplicate and self.states.get(key) == detail:
                return
            self.states[key] = detail
            line = f"{datetime.now():%Y-%m-%d %H:%M:%S}  {SOURCES.get(side, side)}  {kind}  {detail}"
            self.history.append(line)
            self.logger.info(line)

    def show(self, parent):
        window = tk.Toplevel(parent)
        window.title("相机诊断日志")
        tk.Label(window, text=self.file_error or str(self.path)).pack(anchor="w")
        box = tk.Text(window, width=100, height=22)
        box.pack(fill="both", expand=True)
        def refresh_log():
            with self.lock:
                lines = "\n".join(self.history)
            box.configure(state="normal")
            box.delete("1.0", "end")
            box.insert("end", lines)
            box.see("end")
            box.configure(state="disabled")
            window.after(1000, refresh_log)
        refresh_log()


def wrist_command(host, serials, metric, rgb_only=False):
    worker = ROOT / "src/x2_wrist_cameras/x2_wrist_cameras/pc2_capture.py"
    known_hosts = ROOT / ".cache/pc2_known_hosts"
    options = []
    if host == "agi@10.0.1.41" and known_hosts.is_file():
        options = [
            "-o",
            f"UserKnownHostsFile={known_hosts}",
            "-o",
            "StrictHostKeyChecking=yes",
            "-o",
            "PreferredAuthentications=publickey,password",
            "-o",
            "NumberOfPasswordPrompts=2",
        ]
    remote_preview = ["python3", "-u", "-", "--preview"]
    if metric:
        load = f"import sys;exec(compile(sys.stdin.buffer.read({worker.stat().st_size}), 'pc2_capture.py', 'exec'))"
        remote_preview = ["python3", "-u", "-c", load, "--metric-preview"]
    if rgb_only:
        remote_preview.append("--rgb-only")
    remote_preview.extend(serials)
    wrist = [
        "ssh",
        "-T",
        "-o",
        "ConnectTimeout=6",
        *options,
        "-o",
        "ServerAliveInterval=5",
        "-o",
        "ServerAliveCountMax=2",
        "--",
        host,
        shlex.join(remote_preview),
    ]
    return worker, wrist


def read_stream(
    command, sides, frames, status, stop, children, head_state, worker=None
):
    env = os.environ.copy()
    diagnostics = head_state["diagnostics"]
    failed_sides = set()
    child = None
    login_failed = threading.Event()
    metric_mode = worker and "--metric-preview" in command[-1]
    rgb_fallback = False
    clock = None
    stereo = sides == ["stereo"]
    watchdog_stop = threading.Event()
    last_image = time.monotonic()
    def watch(child):
        while not watchdog_stop.wait(.25) and not stop.is_set():
            if time.monotonic()-last_image > 12:
                diagnostics.record("stereo", "恢复", "12 秒未收到新的同步双目帧，重建本地订阅")
                child.terminate()
                return
    probe_stop = threading.Event()
    probes = {}
    def request_rgb(serial, token):
        child.stdin.write(f"refresh {serial} {token}\n".encode())
        child.stdin.flush()

    def probe_clock(pipe):
        while not probe_stop.is_set():
            sent = time.monotonic_ns()
            probes.clear()
            probes[str(sent)] = (sent, time.time_ns())
            try:
                pipe.write(f"{sent}\n".encode())
                pipe.flush()
            except (OSError, ValueError):
                return
            probe_stop.wait(1)


    def relay_ssh_errors(pipe):
        for line in pipe:
            message = line.decode(errors="replace").strip()
            print(message, file=sys.stderr, flush=True)
            if metric_mode and "pyrealsense2" in message:
                diagnostics.record("腕部 SDK", "启动失败", message)
            if any(message in line.lower() for message in (
                b"permission denied (", b"host key verification failed",
                b"remote host identification has changed",
            )):
                login_failed.set()

    if worker and "StrictHostKeyChecking=yes" in command:
        env.update(
            SSH_ASKPASS=str(Path(__file__).with_name("pc2_askpass.py").resolve()),
            SSH_ASKPASS_REQUIRE="force",
            X2_PREVIEW_PID=str(os.getpid()),
        )
    try:
        with subprocess.Popen(
            command,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE if worker else None,
            env=env,
            start_new_session=True,
        ) as child:
            children.append(child)
            if stop.is_set():
                child.terminate()
                return
            if stereo:
                threading.Thread(target=watch, args=(child,), daemon=True).start()
            if worker:
                relay = threading.Thread(target=relay_ssh_errors, args=(child.stderr,), daemon=True)
                relay.start()
            if sides == ["head_depth"]:
                head_state["depth_pipe"] = child.stdin
                if head_state.get("show_depth"):
                    child.stdin.write(b"on\n")
                    child.stdin.flush()
            if sides == ["head"]:
                head_state["pipe"] = child.stdin
            try:
                if worker:
                    child.stdin.write(worker.read_bytes())
                    if metric_mode:
                        child.stdin.flush()
                        threading.Thread(target=probe_clock, args=(child.stdin,), daemon=True).start()
                    else:
                        child.stdin.close()
                for line in child.stdout:
                    if stop.is_set():
                        break
                    try:
                        items = json.loads(line)
                    except (UnicodeError, ValueError):
                        continue
                    if not isinstance(items, list):
                        continue
                    for item in items:
                        if not isinstance(item, dict):
                            continue
                        if metric_mode and "metric_unavailable" in item:
                            rgb_fallback = True
                            probe_stop.set()
                            reason = item["metric_unavailable"]
                            diagnostics.record("腕部 SDK", "仅彩色预览", reason)
                            for wrist_side in sides:
                                status[wrist_side] = reason
                                if wrist_side in ("left", "right"):
                                    head_state["metric"].pop(wrist_side, None)
                            continue
                        if metric_mode and "clock_probe" in item:
                            sent = probes.get(item["clock_probe"])
                            if sent:
                                elapsed = time.monotonic_ns() - sent[0]
                                if elapsed <= 40_000_000:
                                    clock = (time.monotonic(), sent[1] + elapsed//2 - item["pc2_ns"], elapsed//2)
                            continue
                        side = (
                            WRIST_STREAMS.get((item.get("serial"), item.get("kind")))
                            if worker else item.get("side", sides[0])
                        )
                        if side not in sides:
                            continue
                        if "error" in item:
                            if metric_mode:
                                head_state["metric"].pop(side, None)
                            failed_sides.add(side)
                            status[side] = item["error"]
                            diagnostics.record(side, "接收", status[side])
                            frames.pop(side, None)
                            continue
                        try:
                            image = decode_camera_frame(item, side)
                            if stereo:
                                stamps = tuple(item["stamps"])
                                if len(stamps) != 2 or not head_state["health"].update(stamps):
                                    continue
                                last_image = time.monotonic()
                            if rgb_fallback:
                                head_state["metric"][side] = dict(image=image, serial=item["serial"],
                                    generation=item["generation"], refresh=request_rgb)
                            elif metric_mode:
                                metric = decode_metric(item, image, clock)
                                head_state["metric"][side] = metric
                                z = np.nan_to_num(metric["xyz"][:, :, 2]) * 1000
                                depth = z.astype(np.uint16)
                                frames[side + "_depth"] = (time.monotonic(), cv2.rotate(depth, cv2.ROTATE_180)
                                                           if side == "right" else depth)
                        except (TypeError, ValueError, KeyError, cv2.error) as exc:
                            status[side] = f"接收失败 · {exc}"
                            if metric_mode:
                                head_state["metric"].pop(side, None)
                            diagnostics.record(side, "接收", status[side])
                            continue
                        if (
                            side != "head" or item.get("camera") == head_state["source"]
                        ):
                            if side in {"right", "right_depth"}:
                                image = cv2.rotate(image, cv2.ROTATE_180)
                            failed_sides.discard(side)
                            frames[side] = (time.monotonic(), image)
                            diagnostics.record(side, "接收", f"正常 {image.shape[1]}×{image.shape[0]}")
                else:
                    code = child.wait(timeout=1)
                    if worker:
                        relay.join(timeout=1)
                        if login_failed.is_set():
                            return "login_failed"
                    return code
            finally:
                child.terminate()
    except (ValueError, OSError, KeyError, subprocess.TimeoutExpired, cv2.error) as exc:
        print(exc, flush=True)
    finally:
        watchdog_stop.set()
        if stereo:
            head_state["health"].disconnect()
        probe_stop.set()
        if metric_mode:
            head_state["metric"].clear()
        if child in children:
            children.remove(child)
        for side in sides:
            if side not in failed_sides:
                status[side] = "连接中断，请检查终端并重启预览"
            frames.pop(side, None)
    if login_failed.is_set():
        return "login_failed"


def colorize_depth(depth):
    sample = depth[::4, ::4]
    valid = sample[sample > 0]
    if not valid.size:
        return np.zeros((*depth.shape, 3), np.uint8), "无有效深度"
    low, high = np.percentile(valid, [5, 95])
    normalized = np.clip(
        (depth.astype(np.float32) - low) * (255 / max(1, high - low)), 0, 255
    ).astype(np.uint8)
    view = cv2.applyColorMap(255 - normalized, cv2.COLORMAP_TURBO)
    view[depth == 0] = 0
    return view, "按当前帧范围着色，黑色为无效深度"


def annotate(session, image, threshold, board, labels=(), features=None):
    from snack_vision import detect
    view = image.copy()
    messages = []
    drafts = []
    if board:
        gray = cv2.cvtColor(image, cv2.COLOR_BGR2GRAY)
        found, points = cv2.findChessboardCorners(
            gray, (9, 6), cv2.CALIB_CB_FAST_CHECK | cv2.CALIB_CB_ADAPTIVE_THRESH
        )
        if found:
            cv2.drawChessboardCorners(view, (9, 6), points, True)
        return (
            view,
            ("已找到 54 个角点" if found else "请完整拍入 9 × 6 内角点棋盘格"),
            drafts,
        )
    names = dict(labels)
    for label, score, mask in detect(session, image, threshold, features, list(names)):
        contours = cv2.findContours(mask, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)[0]
        if labels and contours:
            contour = max(contours, key=cv2.contourArea)
            approx = cv2.approxPolyDP(
                contour, 0.003 * cv2.arcLength(contour, True), True
            )
            if len(approx) >= 3 and cv2.contourArea(approx) > 0:
                points = approx.reshape(-1, 2) / np.array(
                    [mask.shape[1], mask.shape[0]]
                )
                drafts.append((list(names).index(label), points.tolist()))
        color = (90, 255, 140)
        cv2.drawContours(view, contours, -1, color, 2)
        x, y, width, height = cv2.boundingRect(mask)
        cv2.rectangle(view, (x, y), (x + width - 1, y + height - 1), color, 3)
        text = f"{label} {score:.0%}"
        messages.append(f"{names.get(label, label)} {score:.0%}")
        cv2.putText(
            view,
            text,
            (x, max(20, y - 6)),
            cv2.FONT_HERSHEY_SIMPLEX,
            0.55,
            (0, 225, 255),
            2,
            cv2.LINE_AA,
        )
    return view, " · ".join(messages) or "未检出目标", drafts


def main():
    import onnxruntime as ort
    from open_vocab import DEFAULT, OpenVocabulary, parse_prompts
    from snack_vision import detect
    parser = argparse.ArgumentParser()
    input_mode = parser.add_mutually_exclusive_group()
    input_mode.add_argument("--grasp", action="store_true", help="打开只读抓取位姿预览，默认使用比赛模型")
    input_mode.add_argument("--offline", action="store_true", help="打开本地图片标注")
    input_mode.add_argument("--demo", type=Path, help="用一张本地图片测试多路视图")
    parser.add_argument("--execute-localization", action="store_true", help="点选后执行对位、抬腕、腕部复定位")
    parser.add_argument("--execute-observation", action="store_true",
                        help="在实时预览点选双目目标后执行腕部观察动作")
    parser.add_argument("--host", default="agi@10.0.1.41")
    parser.add_argument("--wrist-source", choices=("auto", "ros", "ssh"), default="auto",
                        help="默认优先订阅机载 ROS 腕部相机话题")
    parser.add_argument("--rgb-only", action="store_true", help="只预览彩色图像（含前视双目）")
    parser.add_argument(
        "--model", type=Path, default=COMMUNITY_MODELS / "yoloe_task4.onnx"
    )
    parser.add_argument(
        "--classes", default=None, help="中文常用商品或英文类别，逗号分隔"
    )
    parser.add_argument("--community", action="store_true", help="使用固定类别模型")
    parser.add_argument("--target", choices=("药盒", "medicine_box"),
                        help="抓取预览仅识别比赛模型中的硬质药盒")
    parser.add_argument("--device", choices=("auto", "cuda", "cpu"), default="auto",
                        help="默认尝试 CUDA，失败后使用 CPU")
    args = parser.parse_args()
    if args.execute_localization:
        if args.wrist_source == "ros":
            parser.error("整机对位与腕部复识别入口使用 PC2 SSH 采集")
        args.execute_observation = True
        args.wrist_source = "ssh"
    if args.execute_observation and (
        args.grasp or args.offline or args.demo or not Path("/.dockerenv").exists()
    ):
        parser.error("--execute-observation 需要在 Docker 中使用实时预览")
    if args.target and (not args.grasp or args.classes is not None):
        parser.error("--target 须与 --grasp 一起使用，不能同时指定 --classes")
    use_competition = args.grasp and (
        args.target is not None or (args.classes is None and not args.community)
    )
    if args.classes is None:
        args.classes = DEFAULT
    live = not (args.offline or args.demo)
    output_dir = Path(
        os.environ.get("X2_DATA_DIR", ROOT.parent.parent / "x2_data")
    ).expanduser() / "out"
    try:
        active = () if args.community or use_competition else parse_prompts(args.classes)
    except ValueError as exc:
        parser.error(str(exc))
    opts = ort.SessionOptions()
    opts.intra_op_num_threads = 4
    opts.add_session_config_entry("session.intra_op.allow_spinning", "0")
    cv2.setNumThreads(1)
    competition_primary = COMMUNITY_MODELS / "yoloe_task4.onnx"
    model_path = competition_primary if use_competition else args.model
    try:
        session = open_session(model_path, opts, args.device)
    except RuntimeError as exc:
        parser.error(str(exc))
    fixed_backend = session.get_providers()[0]
    providers = session.get_providers()
    if fixed_backend == "CUDAExecutionProvider":
        providers[0] = (fixed_backend, {"cudnn_conv_algo_search": "HEURISTIC"})
    print(f"固定模型 {model_path.name} · {fixed_backend}", flush=True)

    def grasp_window(parent, labels, threshold_value, *, competition=False,
                     wrist_frame=None, diagnostics=None):
        vocabulary = None
        primary = session if model_path.resolve() == competition_primary.resolve() else None
        fallback = None

        def competition_instances(model, image):
            return [
                (name, score, mask)
                for name, score, mask in detect(model, image, threshold_value)
                if not args.target or name in {"medicine box", "pharmaceutical box"}
            ]

        def competition_detect(infer):
            nonlocal primary, fallback
            if primary is None:
                primary = open_session(competition_primary, opts, args.device)
            instances = infer(primary)
            model_name = competition_primary.name
            if not instances:
                model_name = "best.onnx"
                if fallback is None:
                    fallback = open_session(COMMUNITY_MODELS / model_name, opts, args.device)
                instances = infer(fallback)
            return [(f"{name} · {model_name}", score, mask) for name, score, mask in instances]

        def segment_head(frame):
            regions = head_regions(frame)
            frame["head_regions_px"] = np.asarray(regions, dtype=int).reshape(-1, 4)
            return competition_detect(lambda model: segment_regions(
                frame, regions, lambda crop: competition_instances(model, crop)))

        def segment(image):
            nonlocal vocabulary
            if competition:
                return competition_detect(lambda model: competition_instances(model, image))
            if not labels:
                return list(detect(session, image, threshold_value))
            if vocabulary is None:
                vocabulary = OpenVocabulary(opts, providers)
            prompts = dict(labels)
            instances = detect(
                vocabulary.segment, image, threshold_value, vocabulary.features(labels), list(prompts)
            )
            return [(prompts[name], score, mask) for name, score, mask in instances]

        preview = GraspPreview(
            parent, segment, execute=args.execute_observation,
            head_detector=segment_head if competition else None,
            head_health=head_state["health"] if args.execute_observation else None,
            wrist_frame=wrist_frame, diagnostics=diagnostics,
            stereo_frame=(lambda: frames.get("stereo")) if args.execute_localization else None,
            metric_frame=head_state["metric"].get if args.execute_localization else None,
        )
        if competition:
            parent.title("X2 · 抓取位姿预览 · 比赛模型")
        return preview

    if args.grasp:
        window = tk.Tk()
        grasp_window(window, active, 0.25, competition=use_competition)
        window.mainloop()
        return

    frames, results, displayed = {}, {}, {}
    status = {
        "head": "等待头部 ROS 2 图像",
        "depth_color": "等待深度相机彩色图像",
        "left": "等待左腕彩色图像",
        "right": "等待右腕彩色图像",
        "head_depth": "等待头部深度图像",
        "stereo": "等待前视双目同步图像和标定",
        "left_depth": "等待左腕深度图像",
        "right_depth": "等待右腕深度图像",
    }
    sources = {"photo": "本地原图"} if args.offline else {
        side: label for side, label in SOURCES.items()
        if (not args.rgb_only or side not in DEPTH_SOURCES)
        and (not args.execute_observation or side not in {"head", "depth_color", "head_depth"})
    }
    status["photo"] = "点击上方「打开图片」，选择原始照片"
    children = []
    diagnostics = PreviewDiagnostics(output_dir / "preview_logs") if live else None
    head_state = {"health": HeadHealth(), "metric": {}, "source": next(iter(HEAD.values())), "diagnostics": diagnostics}
    stop = threading.Event()
    recording = {"process": None, "worker": None, "done": False}
    closing = {"requested": False}

    # A terminal sends SIGINT, while a focused Tk window receives a key event.
    grasp = None
    def request_stop(*_):
        if args.execute_localization and grasp is not None:
            grasp.stop_motion()
        closing["requested"] = True
        if recording.get("process") is not None and not recording.get("done"):
            stop_recording()
        else:
            stop.set()
        return "break"

    signal.signal(signal.SIGINT, request_stop)
    signal.signal(signal.SIGTERM, request_stop)
    if args.demo:
        image = cv2.imread(str(args.demo))
        if image is None:
            parser.error("无法读取演示图片")
        demo_depth = cv2.cvtColor(image, cv2.COLOR_BGR2GRAY).astype(np.uint16) * 16
        frames.update({
            side: (time.monotonic(), demo_depth if side in DEPTH_SOURCES else image)
            for side in sources
        })
    elif not args.offline:
        head = [
            "bash",
            "-c",
            'source /opt/ros/humble/setup.bash && exec python3 -u /workspace/src/x2_wrist_cameras/x2_wrist_cameras/preview_head.py "$@"',
            "preview_head",
        ]
        if Path("/.dockerenv").exists():
            os.environ.setdefault("ROS_DOMAIN_ID", "0")
            os.environ["ROS_LOCALHOST_ONLY"] = "0"
        else:
            head = [
                "docker",
                "exec",
                "-i",
                "-e",
                "ROS_DOMAIN_ID=" + os.environ.get("ROS_DOMAIN_ID", "0"),
                "-e",
                "ROS_LOCALHOST_ONLY=0",
                "x2-sim",
                *head,
            ]
        worker, wrist = wrist_command(args.host, CAMERAS.values(), args.execute_localization, args.rgb_only)
        def read_wrists():
            sides = [
                side for side in WRIST_STREAMS.values()
                if not args.rgb_only or side not in DEPTH_SOURCES
            ]
            common = (frames, status, stop, children, head_state)
            if args.wrist_source != "ssh" and (
                args.wrist_source == "ros" or args.host == "agi@10.0.1.41"
            ):
                command = [*head, "--wrists"]
                if args.rgb_only:
                    command.append("--rgb-only")
                if args.wrist_source == "auto":
                    command.append("--allow-ssh")
                print("腕部相机：订阅机载 ROS 2 话题", flush=True)
                while not stop.is_set():
                    result = read_stream(command, sides, *common)
                    if result == 2 and args.wrist_source == "auto":
                        break
                    if stop.is_set():
                        return
                    diagnostics.record("腕部 ROS", "进程", f"订阅进程结束（{result}），2 秒后重启")
                    if stop.wait(2):
                        return
                print("未发现腕部 ROS 2 发布端，改用 PC2 SSH 采集", flush=True)
            delay = 2
            while not stop.is_set():
                for side in sides:
                    status[side] = "连接 PC2 中，请留意密码弹窗"
                started = time.monotonic()
                result = read_stream(wrist, sides, *common, worker)
                if result == "login_failed":
                    for side in sides:
                        status[side] = "PC2 登录或主机校验失败，请检查终端后重开预览"
                    return
                if time.monotonic() - started > 30:
                    delay = 2
                for side in sides:
                    status[side] = f"PC2 连接中断，{delay} 秒后重连"
                if stop.wait(delay):
                    return
                delay = min(delay * 2, 15)

        threading.Thread(target=read_wrists, daemon=True).start()
        def stereo_stream(*args):
            while not stop.is_set():
                read_stream(*args)
                if stop.wait(1):
                    return
                diagnostics.record("stereo", "恢复", "正在重新订阅头前双目")
        for command, sides in [
            (head, ["head"]),
            ([*head, DEPTH_COLOR], ["depth_color"]),
            ([*head, "--stereo"], ["stereo"]),
            ([*head, DEPTH_COLOR, "--depth", "--paused"], ["head_depth"]),
        ]:
            if sides[0] not in sources:
                continue
            threading.Thread(
                target=stereo_stream if sides == ["stereo"] else read_stream,
                args=(
                    command,
                    sides,
                    frames,
                    status,
                    stop,
                    children,
                    head_state,
                ),
                daemon=True,
            ).start()

    window = tk.Tk()
    window.title("X2 · 双目与腕部观察" if args.execute_observation else "X2 · 零食识别与深度预览")
    window.configure(bg=BG)
    columns = sum(side not in DEPTH_SOURCES for side in sources)
    width = min(540, (window.winfo_screenwidth() - 100) // columns)
    height = width * 3 // 4
    if args.offline:
        width = min(1160, window.winfo_screenwidth() - 90)
        height = min(660, window.winfo_screenheight() - 320)
    else:
        height = min(height, max(90, window.winfo_screenheight() - 535))

    def label(parent, text, size=12, bg=BG, color=TEXT):
        return tk.Label(
            parent, text=text, font=("Sans", size), bg=bg, fg=color, anchor="w"
        )

    label(
        window,
        "X2   /   零食识别"
        + (
            "     ·     离线标注"
            if args.offline
            else "     ·     离线演示，深度为模拟画面"
            if args.demo
            else "     ·     实时预览"
        ),
        18,
    ).pack(anchor="w", padx=18, pady=14)
    controls = tk.Frame(window, bg=BG)
    controls.pack(fill="x", padx=18, pady=(0, 10))

    def select_camera(name):
        if "pipe" not in head_state:
            return
        try:
            head_state["source"] = HEAD[name]
            frames.pop("head", None)
            results.pop("head", None)
            displayed.pop("head", None)
            pipe = head_state["pipe"]
            pipe.write((HEAD[name] + "\n").encode())
            pipe.flush()
        except (OSError, ValueError):
            status["head"] = "头部连接中断，请重启预览"

    def open_photo():
        path = filedialog.askopenfilename(
            parent=window,
            initialdir=output_dir,
            filetypes=[("原始照片", "*.png *.jpg *.jpeg *.JPG *.JPEG *.PNG")],
        )
        if not path:
            return
        image = cv2.imread(path)
        if image is None or Path(path).stem.endswith("_preview"):
            note.configure(text="请选择可读取的原图，避免带有识别标记的预览图")
            return
        displayed.clear()
        results.clear()
        frames["photo"] = (time.monotonic(), image)
        note.configure(text=path)

    if args.offline:
        tk.Button(controls, text="打开图片", command=open_photo).pack(
            side="left", padx=8
        )
    elif not args.demo and "head" in sources:
        camera_name = tk.StringVar(value=next(iter(HEAD)))
        tk.OptionMenu(controls, camera_name, *HEAD, command=select_camera).pack(
            side="left", padx=(0, 8)
        )
    label(controls, "商品名称").pack(side="left")
    entry = tk.Entry(controls, font=("Sans", 12), width=38, relief="flat")
    entry.insert(0, args.classes)
    entry.pack(side="left", fill="x", expand=True, padx=10, ipady=5)
    status_bar = tk.Frame(window, bg=BG)
    status_bar.pack(fill="x", padx=18, pady=(0, 8))
    state = label(status_bar, "", 11, color=GREEN)
    state.pack(side="left")
    backend_label = label(status_bar, "", 11)
    backend_label.pack(side="right")
    if diagnostics:
        tk.Button(status_bar, text="诊断日志", command=lambda: diagnostics.show(window)).pack(side="right")
    show_result = tk.BooleanVar(value=not live or args.community)
    if live:
        tk.Checkbutton(
            status_bar, text="显示识别帧", variable=show_result, bg=BG, fg=TEXT,
            selectcolor=PANEL, activebackground=BG, activeforeground=GREEN,
        ).pack(side="right", padx=12)

    def describe():
        state.configure(
            text="开放词汇  ·  " + "、".join(name for _, name in active)
            if active
            else "固定模型  ·  " + args.model.name,
            wraplength=width * columns,
        )

    def apply(event=None, fixed=False):
        nonlocal active
        try:
            active = () if fixed else parse_prompts(entry.get())
        except ValueError as exc:
            state.configure(text=f"{exc}（仍使用原类别）")
            return
        if fixed:
            show_result.set(True)
        describe()
        window.focus_set()

    tk.Button(controls, text="应用开放词汇", bg=GREEN, command=apply).pack(side="left")
    tk.Button(controls, text="社区模型", command=lambda: apply(fixed=True)).pack(
        side="left", padx=6
    )

    def show_grasp():
        nonlocal grasp
        if grasp is not None and grasp.window.winfo_exists():
            grasp.window.lift()
            return
        grasp = grasp_window(
            tk.Toplevel(window), (), threshold.get() / 100, competition=True,
            wrist_frame=frames.get if live else None, diagnostics=diagnostics,
        )

    tk.Button(controls, text="腕部观察" if args.execute_observation else "抓取位姿预览",
              command=show_grasp).pack(side="left", padx=6)
    entry.bind("<Return>", apply)
    describe()
    row = tk.Frame(window, bg=BG)
    row.pack(padx=10)
    panels = {}
    for index, (side, name) in enumerate(sources.items()):
        card = tk.Frame(row, bg=PANEL)
        position = index + 1 if side in DEPTH_SOURCES else index
        card.grid(row=position // columns, column=position % columns, padx=6, pady=4)
        label(card, name, 14, PANEL).pack(anchor="w", padx=10, pady=8)
        canvas = tk.Canvas(
            card, width=width, height=height, bg="#080f16", highlightthickness=0
        )
        canvas.pack()
        canvas.create_image(0, 0, anchor="nw", tags="frame")
        info = label(card, "", 11, PANEL, GREEN)
        info.configure(wraplength=width - 22, height=3, justify="left")
        info.pack(fill="x", padx=8)
        panels[side] = canvas, info
    show_depth = tk.BooleanVar(value=bool(args.demo and not args.rgb_only))

    def set_head_depth(enabled):
        head_state["show_depth"] = enabled
        pipe = head_state.get("depth_pipe")
        if pipe is not None:
            try:
                pipe.write(b"on\n" if enabled else b"off\n")
                pipe.flush()
            except (OSError, ValueError):
                status["head_depth"] = "头部深度连接中断，请重启预览"
        if not enabled and live:
            frames.pop("head_depth", None)

    def toggle_depth():
        visible = show_depth.get()
        set_head_depth(visible)
        panel_height = min(height, max(70, (window.winfo_screenheight() - 640) // 2)) if visible else height
        for side, (canvas, info) in panels.items():
            if side in DEPTH_SOURCES:
                if visible:
                    canvas.master.grid()
                else:
                    canvas.master.grid_remove()
            canvas.configure(height=panel_height)
            info.configure(height=2 if visible else 3)
        displayed.clear()

    if "head_depth" in panels:
        tk.Checkbutton(
            status_bar, text="显示深度", variable=show_depth, command=toggle_depth,
            bg=BG, fg=TEXT, selectcolor=PANEL, activebackground=BG, activeforeground=GREEN,
        ).pack(side="right", padx=12)
        toggle_depth()

    bar = tk.Frame(window, bg=BG)
    bar.pack(fill="x", padx=16, pady=12)
    board = tk.BooleanVar()
    capture_only = tk.BooleanVar()
    if not args.offline:
        tk.Checkbutton(
            bar, text="仅采图", variable=capture_only, bg=BG, fg=TEXT,
            selectcolor=PANEL, activebackground=BG, activeforeground=GREEN,
        ).pack(side="left", padx=8)
    threshold = tk.Scale(
        bar,
        from_=5,
        to=95,
        orient="horizontal",
        label="置信度 %",
        bg=BG,
        fg=TEXT,
        highlightthickness=0,
        length=180,
    )
    threshold.set(25)
    threshold.pack(side="left")
    tk.Checkbutton(
        bar,
        text="棋盘格检查",
        variable=board,
        bg=BG,
        fg=TEXT,
        selectcolor=PANEL,
        activebackground=BG,
        activeforeground=GREEN,
    ).pack(side="left", padx=16)
    note = label(
        window,
        "打开原图，点击画面核对轮廓并保存标签"
        if args.offline
        else "在「腕部观察」窗口点选零食执行抬手"
        if args.execute_observation
        else "点击彩色画面标注最近识别帧   ·   空格保存当前画面   ·   Ctrl+C / Esc 退出",
        11,
    )
    note.pack(anchor="w", padx=18, pady=(0, 12))

    if live and not args.execute_observation:
        record_root = output_dir / "snack_episodes"
        record_frame = tk.Frame(window, bg=BG)
        record_frame.pack(fill="x", padx=18, pady=(0, 10))
        label(record_frame, "episode", 11).pack(side="left", padx=(0, 6))
        episode_name = tk.StringVar(
            value="snack_" + datetime.now().strftime("%Y%m%d_%H%M%S")
        )
        episode_entry = tk.Entry(
            record_frame, textvariable=episode_name, font=("Sans", 11), width=22
        )
        episode_entry.pack(side="left", padx=(0, 12), ipady=4)
        label(record_frame, "保存目录", 11).pack(side="left", padx=(0, 6))
        record_directory = tk.StringVar(value=str(record_root))
        directory_entry = tk.Entry(
            record_frame, textvariable=record_directory, font=("Sans", 11)
        )
        directory_entry.pack(side="left", fill="x", expand=True, padx=(0, 6), ipady=4)
        record_status = label(window, "等待采集", 11, color=GREEN)
        record_status.pack(fill="x", padx=18, pady=(0, 8))
        record_status.configure(wraplength=width * columns)
        record_button = tk.Button(record_frame, text="开始录制", bg=GREEN, fg=BG)
        record_button.pack(side="right")

        def open_replay():
            try:
                subprocess.Popen([str(ROOT / "scripts" / "review_mcap.sh")], start_new_session=True)
            except OSError as exc:
                note.configure(text=f"打开回放失败：{exc}")

        tk.Button(record_frame, text="回放 MCAP", command=open_replay).pack(side="right", padx=8)

        def choose_record_directory():
            current_directory = Path(record_directory.get()).expanduser()
            initial_directory = (
                current_directory
                if current_directory.is_dir()
                else output_dir if output_dir.is_dir() else Path.home()
            )
            selected = filedialog.askdirectory(
                parent=window,
                initialdir=str(initial_directory),
                mustexist=True,
                title="选择 MCAP episode 保存目录",
            )
            if selected:
                record_directory.set(selected)

        tk.Button(
            record_frame,
            text="选择…",
            command=choose_record_directory,
        ).pack(side="right", padx=(0, 6))

        def finalize_recording(send_interrupt):
            process = recording["process"]
            bag_path = recording["path"]
            notes_path = recording["notes_path"]
            log_handle = recording.get("log_handle")
            return_code = process.poll()
            verification = ""
            try:
                if return_code is None and send_interrupt:
                    process.send_signal(signal.SIGINT)
                try:
                    return_code = process.wait(timeout=25)
                except subprocess.TimeoutExpired:
                    process.terminate()
                    try:
                        return_code = process.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        return_code = process.wait()

                metadata = bag_path / "metadata.yaml"
                if metadata.is_file():
                    result = subprocess.run(
                        ["ros2", "run", "x2_data_capture", "verify_episode", str(bag_path)],
                        capture_output=True,
                        text=True,
                        timeout=60,
                        check=False,
                    )
                    verification = (result.stdout + result.stderr).strip()
                else:
                    verification = "MCAP 尚未生成 metadata.yaml，录包可能未正常收尾。"

                try:
                    metadata_json = json.loads(notes_path.read_text(encoding="utf-8"))
                    metadata_json.update(
                        stopped_at=datetime.now().astimezone().isoformat(),
                        recorder_return_code=return_code,
                        verification=verification,
                    )
                    notes_path.write_text(
                        json.dumps(metadata_json, ensure_ascii=False, indent=2) + "\n",
                        encoding="utf-8",
                    )
                except (OSError, ValueError):
                    pass
            except (OSError, subprocess.SubprocessError) as exc:
                verification = f"录包收尾/验证失败：{exc}"
            finally:
                if log_handle is not None:
                    log_handle.close()
                recording["return_code"] = return_code
                recording["verification"] = verification
                recording["done"] = True

        def stop_recording(send_interrupt=True):
            process = recording.get("process")
            if process is None or recording.get("stopping") or recording.get("done"):
                return
            recording["stopping"] = True
            record_button.configure(text="正在收尾…", state="disabled")
            record_status.configure(text="停止中，等待 MCAP 收尾…")
            worker = threading.Thread(
                target=finalize_recording,
                args=(send_interrupt,),
                daemon=True,
            )
            recording["worker"] = worker
            worker.start()

        def check_hidden_depth(deadline):
            if stop.is_set() or closing["requested"]:
                return
            sample = frames.get("head_depth")
            ready = sample is not None and time.monotonic() - sample[0] <= FRAME_TIMEOUT
            if not ready and time.monotonic() < deadline:
                window.after(100, check_hidden_depth, deadline)
                return
            record_button.configure(state="normal")
            if not show_depth.get():
                set_head_depth(False)
            if ready:
                start_recording(depth_checked=True)
            else:
                record_status.configure(text="头部深度未收到有效帧，请打开显示深度检查")

        def start_recording(depth_checked=False):
            if recording.get("process") is not None and not recording.get("done"):
                stop_recording()
                return

            name = episode_name.get().strip()
            if not name or name in {".", ".."} or Path(name).name != name:
                record_status.configure(text="episode 名称无效")
                return
            folder = Path(record_directory.get()).expanduser()
            if not folder.is_absolute():
                record_status.configure(text="请输入绝对保存目录")
                return
            bag_path = folder / name
            notes_path = folder / f"{name}.notes.json"
            if bag_path.exists() or notes_path.exists():
                record_status.configure(text="名称已存在，请换一个")
                return

            camera_waiting = [
                SOURCES[side]
                for side in sources
                if side != "stereo" and (side != "head_depth" or show_depth.get())
                if side not in frames or time.monotonic() - frames[side][0] > FRAME_TIMEOUT
            ]
            if camera_waiting:
                record_status.configure(
                    text="相机未就绪：" + "、".join(camera_waiting[:3])
                )
                return

            if "head_depth" in sources and not show_depth.get() and not depth_checked:
                record_button.configure(state="disabled")
                record_status.configure(text="正在检查头部深度…")
                set_head_depth(True)
                window.after(100, check_hidden_depth, time.monotonic() + 6)
                return

            try:
                topic_result = subprocess.run(
                    ["ros2", "topic", "list"],
                    capture_output=True,
                    text=True,
                    timeout=15,
                    check=True,
                )
            except (OSError, subprocess.SubprocessError) as exc:
                record_status.configure(text=f"ROS 2 检查失败：{exc}")
                return
            available_topics = set(topic_result.stdout.splitlines())
            missing_topics = [
                topic for topic in RECORD_TOPICS if topic not in available_topics
            ]
            if missing_topics:
                record_status.configure(
                    text="缺少话题：" + missing_topics[0].rsplit("/", 1)[-1]
                )
                note.configure(text="相机/关节流未齐全，本次没有开始录制")
                return

            qos_path = ROOT / "src/x2_data_capture/config/record_qos.yaml"
            if not qos_path.is_file():
                record_status.configure(text="找不到 MCAP QoS 配置")
                return
            try:
                folder.mkdir(parents=True, exist_ok=True)
                log_path = folder / f"{name}.recorder.log"
                if log_path.exists():
                    record_status.configure(text="录制日志已存在，请换一个名称")
                    return
                notes = {
                    "episode": name,
                    "recording_started_at": datetime.now().astimezone().isoformat(),
                    "mcap_path": str(bag_path),
                    "topics": list(RECORD_TOPICS),
                    "wrist_timestamp": (
                        "PC2 wrist RGB-D stamps are assigned when frames arrive at the "
                        "recording computer."
                    ),
                    "calibration": (
                        "Head camera_info is recorded. Wrist camera intrinsics and hand-eye "
                        "extrinsics require separate calibration."
                    ),
                }
                command = [
                    "ros2",
                    "bag",
                    "record",
                    "-s",
                    "mcap",
                    "-o",
                    str(bag_path),
                    "--qos-profile-overrides-path",
                    str(qos_path),
                    *RECORD_TOPICS,
                ]
                notes_path.write_text(
                    json.dumps(notes, ensure_ascii=False, indent=2) + "\n",
                    encoding="utf-8",
                )
                log_handle = log_path.open("x", encoding="utf-8")
                try:
                    process = subprocess.Popen(
                        command,
                        stdout=log_handle,
                        stderr=subprocess.STDOUT,
                        start_new_session=True,
                    )
                except OSError:
                    log_handle.close()
                    notes_path.unlink(missing_ok=True)
                    raise
            except (OSError, ValueError) as exc:
                record_status.configure(text=f"录制启动失败：{exc}")
                return

            recording.update(
                process=process,
                path=bag_path,
                notes_path=notes_path,
                log_handle=log_handle,
                started=time.monotonic(),
                stopping=False,
                done=False,
                reported=False,
            )
            record_button.configure(text="停止录制", state="normal")
            record_status.configure(text="正在录制  00:00")
            note.configure(text=f"MCAP 正在写入 {bag_path}")

        record_button.configure(command=start_recording)
        if os.environ.get("X2_MCAP_UNAVAILABLE") == "1":
            record_button.configure(state="disabled")
            record_status.configure(text="仅预览 · 当前容器缺少 MCAP 录制插件", fg="#ffbe72")
    settings = (0.25, False, active, False)
    inference_backend = fixed_backend
    rendered_at = {side: deque(maxlen=16) for side in panels}
    render_rates = {}
    inference_rates = {}
    last_show_annotated = show_result.get()

    def save(event=None):
        folder = (
            output_dir / "snack_preview" / datetime.now().strftime("%Y%m%d_%H%M%S_%f")
        )
        if not displayed:
            note.configure(text="暂无可保存的画面")
            return
        folder.mkdir(parents=True)
        metadata = {}
        camera_ids = {
            **CAMERAS, "head": head_state["source"],
            "depth_color": DEPTH_COLOR, "head_depth": DEPTH_COLOR, "stereo": STEREO_COLOR,
            **{f"{side}_depth": serial for side, serial in CAMERAS.items()},
        }
        for side, (stamp, raw, view, message, drafts, mode) in displayed.items():
            metadata[side] = {
                "result": message,
                "source": "demo" if args.demo else "live",
                "camera": camera_ids[side],
            }
            if side in DEPTH_SOURCES:
                metadata[side]["encoding"] = "16UC1"
            else:
                metadata[side].update(threshold=mode[0], board=mode[1], prompts=dict(mode[2]))
            for suffix, image in [("", raw), ("_preview", view)]:
                if not cv2.imwrite(str(folder / f"{side}{suffix}.png"), image):
                    note.configure(text="保存失败，请检查磁盘空间")
                    return
        (folder / "metadata.json").write_text(
            json.dumps(metadata, ensure_ascii=False, indent=2)
        )
        note.configure(
            text=f"已保存 {len(displayed)} 路画面至 {folder}"
        )

    if not args.offline:
        tk.Button(bar, text="保存画面", command=save, bg=GREEN, fg=BG).pack(side="left")

    def label_frame(side):
        current = results.get(side)
        if (
            not current
            or side not in displayed
            or current[-1] != settings
            or current[-1][1]
            or current[-1][3]
            or not current[-1][2]
            or current[-1][2] != active
            or (live and time.monotonic() - current[0] > FRAME_TIMEOUT)
        ):
            note.configure(text="请关闭仅采图和棋盘格，等待开放词汇识别完成后再点击画面")
            return
        _, raw, _, _, drafts, mode = current
        destination = "demo_labels" if args.demo else "snack_yolo"
        review(window, output_dir / destination, side, raw, mode[2], drafts, note)

    for camera, (canvas, _) in panels.items():
        if camera in DEPTH_SOURCES:
            continue
        canvas.configure(cursor="hand2")
        canvas.bind("<Button-1>", lambda event, camera=camera: label_frame(camera))

    def infer():
        nonlocal inference_backend
        vocabulary = None
        cached = None
        features = None
        inferred_at = {side: deque(maxlen=8) for side in sources}
        while not stop.wait(0.01):
            for side in sources:
                if side in DEPTH_SOURCES:
                    continue
                if stop.is_set():
                    return
                head_source = head_state["source"]
                frame = frames.get(side)
                mode = settings
                previous = results.get(side)
                if mode[3] or frame is None or (
                    previous and previous[0] == frame[0] and previous[-1] == mode
                ):
                    continue
                stamp, raw = frame
                threshold_value, check_board, labels, _ = mode
                try:
                    if labels and not check_board:
                        if vocabulary is None:
                            vocabulary = OpenVocabulary(opts, providers)
                            print(f"开放词汇推理后端：{vocabulary.segment.get_providers()[0]}", flush=True)
                        inference_backend = vocabulary.segment.get_providers()[0]
                        if cached != labels:
                            features = vocabulary.features(labels)
                            cached = labels
                        view, message, drafts = annotate(
                            vocabulary.segment,
                            raw,
                            threshold_value,
                            False,
                            labels,
                            features,
                        )
                    else:
                        inference_backend = fixed_backend
                        view, message, drafts = annotate(
                            session, raw, threshold_value, check_board
                        )
                except (ValueError, RuntimeError, OSError, cv2.error) as exc:
                    view, message, drafts = raw, f"识别失败：{str(exc)[:100]}", []

                # Ignore an in-flight result after switching cameras or modes.
                if mode != settings or (side == "head" and head_source != head_state["source"]):
                    continue
                updates = inferred_at[side]
                completed = time.monotonic()
                if (
                    previous is None or previous[-1] != mode
                    or (updates and completed - updates[-1] > FRAME_TIMEOUT)
                ):
                    updates.clear()
                inference_rates[side] = record_rate(updates, completed)
                if diagnostics and not check_board:
                    outcome = message if message.startswith(("未检出目标", "识别失败")) else "已检出目标"
                    diagnostics.record(side, "推理", outcome)
                results[side] = (stamp, raw, view, message, drafts, mode)

    def refresh():
        nonlocal settings, last_show_annotated
        if stop.is_set():
            window.destroy()
            return
        now = time.monotonic()
        if live and recording.get("process") is not None:
            if (
                not recording.get("done")
                and not recording.get("stopping")
                and recording["process"].poll() is not None
            ):
                stop_recording(send_interrupt=False)
                record_status.configure(text="录制进程已退出，正在检查 MCAP…")
            if not recording.get("done") and not recording.get("stopping"):
                elapsed = int(now - recording["started"])
                hours, remainder = divmod(elapsed, 3600)
                minutes, seconds = divmod(remainder, 60)
                record_status.configure(
                    text=f"正在录制  {hours:02d}:{minutes:02d}:{seconds:02d}"
                )
            if recording.get("done") and not recording.get("reported"):
                recording["reported"] = True
                verification = recording.get("verification", "")
                if verification.startswith("Episode:") and "Status: OK" in verification:
                    record_status.configure(text="录制完成，数据检查通过")
                elif "Status: INCOMPLETE" in verification or "Status: EMPTY" in verification:
                    record_status.configure(text="录制已收尾，但数据检查未通过")
                elif verification:
                    summary = verification.splitlines()[-1]
                    record_status.configure(text=f"录制收尾完成：{summary}")
                else:
                    record_status.configure(
                        text=f"录制收尾完成，退出码 {recording.get('return_code')}"
                    )
                record_button.configure(text="开始录制", state="normal")
                if closing["requested"]:
                    stop.set()
                    window.destroy()
                    return
        settings = (threshold.get() / 100, board.get(), active, capture_only.get())
        provider = "CUDA" if inference_backend == "CUDAExecutionProvider" else "CPU"
        if settings[3]:
            backend_label.configure(text="仅采图")
        else:
            backend_label.configure(text="棋盘格" if settings[1] else f"模型推理  {provider}")
        show_annotated = show_result.get() or settings[1]
        if show_annotated != last_show_annotated:
            last_show_annotated = show_annotated
            for side in panels:
                if side not in DEPTH_SOURCES:
                    rendered_at[side].clear()
                    render_rates.pop(side, None)
        for side, (canvas, info) in panels.items():
            if side in DEPTH_SOURCES and not show_depth.get():
                continue
            frame = frames.get(side)
            if frame is None or (live and now - frame[0] > FRAME_TIMEOUT):
                if live and frame is not None:
                    diagnostics.record(side, "接收", "超过 3 秒无新帧")
                canvas.itemconfigure("frame", image="")
                info.configure(
                    text=status[side] if frame is None else "图像接收中断，等待新画面…"
                )
                displayed.pop(side, None)
                rendered_at[side].clear()
                render_rates.pop(side, None)
                continue

            stamp, raw = frame
            depth = side in DEPTH_SOURCES
            analysis = results.get(side)
            if analysis and (
                settings[3] or analysis[-1] != settings
                or (live and now - analysis[0] > FRAME_TIMEOUT)
                or (args.offline and stamp != analysis[0])
            ):
                analysis = None
            current = displayed.get(side)
            if show_annotated and analysis is not None:
                result = analysis
            else:
                mode = None if depth else settings
                if (
                    current and current[0] == stamp and current[-1] == mode
                    and (depth or current[2] is raw)
                ):
                    result = current
                else:
                    if depth:
                        view, message = colorize_depth(raw)
                    else:
                        view, message = raw, "仅采图" if settings[3] else "实时原图"
                    result = (stamp, raw, view, message, [], mode)
            if current is not result:
                image = result[2]
                h, w = image.shape[:2]
                panel_height = int(canvas.cget("height"))
                scale = min(width / w, panel_height / h)
                resized = cv2.resize(image, (round(w * scale), round(h * scale)))
                rgb = cv2.cvtColor(resized, cv2.COLOR_BGR2RGB)
                header = f"P6\n{rgb.shape[1]} {rgb.shape[0]}\n255\n".encode()
                canvas.photo = tk.PhotoImage(data=header + rgb.tobytes(), format="PPM")
                canvas.coords(
                    "frame",
                    (width - resized.shape[1]) // 2,
                    (panel_height - resized.shape[0]) // 2,
                )
                canvas.itemconfigure("frame", image=canvas.photo)
                if live and (current is None or current[0] != result[0]):
                    render_rates[side] = record_rate(rendered_at[side], now)
                displayed[side] = result
            detail = result[3]
            if not depth and not settings[3]:
                if analysis is None:
                    detail = "等待识别…"
                elif result is not analysis:
                    detail = f"最近识别 · {analysis[3]}"
            if live:
                rates = [f"画面 {render_rates[side]:.1f} FPS"] if render_rates.get(side) else []
                if analysis and inference_rates.get(side):
                    rates.append(f"识别 {inference_rates[side]:.1f} FPS")
                if rates:
                    detail += "\n" + " · ".join(rates)
            if info.cget("text") != detail:
                info.configure(text=detail)
        window.after(33, refresh)

    if not args.offline:
        window.bind("<space>", lambda event: save() if event.widget != entry else None)
    window.protocol("WM_DELETE_WINDOW", request_stop)
    for key in ("<Control-c>", "<Control-C>", "<Escape>"):
        window.bind(key, request_stop)
    for key in ("q", "Q"):
        window.bind(
            key, lambda event: request_stop() if event.widget != entry else None
        )
    tk.Button(bar, text="退出", command=request_stop).pack(side="right", padx=8)
    inference = threading.Thread(target=infer)
    inference.start()
    try:
        refresh()
        window.mainloop()
    finally:
        process = recording.get("process")
        if process is not None and not recording.get("done"):
            if process.poll() is None:
                process.send_signal(signal.SIGINT)
            worker = recording.get("worker")
            if worker is None:
                finalize_recording(send_interrupt=False)
            else:
                worker.join(timeout=100)
                if worker.is_alive():
                    process.kill()
                    worker.join(timeout=10)
        stop.set()
        for child in list(children):
            if child.stdin and not child.stdin.closed:
                child.stdin.close()
            if child.args[0] == "ssh" and child.poll() is None:
                try:
                    os.killpg(child.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
        for child in list(children):
            try:
                child.wait(timeout=0.6)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
        inference.join(timeout=1)
        if inference.is_alive():
            # Some native camera/ONNX calls cannot be interrupted by Python.
            os._exit(0)


if __name__ == "__main__":
    main()
