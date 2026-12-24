"""X2 Ultra: read posture, accumulate and execute bounded posture increments."""

import argparse
import math
import os
import re
import signal
import time
import xml.etree.ElementTree as ET
from pathlib import Path

import numpy as np
import rclpy
from aimdk_msgs.msg import (
    HandStateArray,
    JointCommandArray,
    JointStateArray,
    McCommonState,
    UpperBodyCommandArray,
)
from aimdk_msgs.srv import SetMcAction
from rclpy.qos import QoSProfile, ReliabilityPolicy
from scipy.optimize import least_squares
from scipy.spatial.transform import Rotation

_URDF_RELATIVE = Path("sim_mujoco/configuration/robot/x2_urdf_v1.4/X2-Ultra_omnipicker.urdf")
_ROOT_CANDIDATES = (
    Path(os.environ["X2_SIM_ROOT"]) if os.environ.get("X2_SIM_ROOT") else None,
    Path("/workspace"),
    Path(__file__).resolve().parents[3],
)
ROOT = next((root for root in _ROOT_CANDIDATES if root and (root / _URDF_RELATIVE).is_file()),
            Path("/workspace"))
URDF = ROOT / _URDF_RELATIVE
SD, HO, URS = "STAND_DEFAULT", "HEAD_ONLY", "UPPERBODY_REMOTE_SPLIT"
TOPIC = "/mc/upper_body_command"
SIDES = ("left", "right")
ARM = (
    "shoulder_pitch",
    "shoulder_roll",
    "shoulder_yaw",
    "elbow",
    "wrist_yaw",
    "wrist_pitch",
    "wrist_roll",
)
JOINTS = ["head_yaw_joint", "head_pitch_joint"] + [
    f"{s}_{name}_joint" for s in SIDES for name in ARM
]
SLICES = (slice(2, 9), slice(9, 16))


class Geometry:
    def __init__(self):
        joints = {j.get("name"): j for j in ET.parse(URDF).findall("joint")}
        self.limits = np.array(
            [
                [float(joints[name].find("limit").get(k)) for k in ("lower", "upper")]
                for name in JOINTS
            ]
        )
        self.chains = []
        for sl, letter in zip(SLICES, "LR"):
            chain = []
            for name in JOINTS[sl] + [letter + "_omnipicker_joint"]:
                j = joints[name]
                origin = j.find("origin")
                xyz = np.fromstring(origin.get("xyz"), sep=" ")
                rotation = Rotation.from_euler(
                    "xyz", np.fromstring(origin.get("rpy"), sep=" ")
                ).as_matrix()
                axis = (
                    np.fromstring(j.find("axis").get("xyz"), sep=" ")
                    if j.get("type") != "fixed"
                    else np.zeros(3)
                )
                chain.append((xyz, rotation, axis))
            self.chains.append(chain)

    def pose(self, q, side):
        p, r = np.zeros(3), np.eye(3)
        for (xyz, rotation, axis), angle in zip(
            self.chains[side], [*q[SLICES[side]], 0.0]
        ):
            p += r @ xyz
            r = r @ rotation @ Rotation.from_rotvec(axis * angle).as_matrix()
        return p, r

    def translate(self, q, side, delta, offset):
        # Preserve gripper orientation, so all rigid points shift equally.
        sl = SLICES[side]
        p, r = self.pose(q, side)
        target = q.copy()

        def error(angles):
            target[sl] = angles
            pos, rot = self.pose(target, side)
            return np.r_[
                pos - p - delta, 0.12 * (rot - r).ravel(), 0.002 * (angles - q[sl])
            ]

        # Solve for measured displacement, with the actual command constrained by URDF.
        bounds = self.limits[sl].T - offset[sl]
        # A loaded shoulder can already be just outside the nominal interval.
        # Do not plan any further travel in that direction.
        lo, hi = self.limits[sl].T
        bounds[0] = np.maximum(bounds[0], np.minimum(lo, q[sl]))
        bounds[1] = np.minimum(bounds[1], np.maximum(hi, q[sl]))
        result = least_squares(error, q[sl], bounds=bounds, max_nfev=50)
        target[sl] = result.x
        if np.linalg.norm(result.fun[:12]) > 0.00045 or np.max(
            abs(target - q)
        ) > math.radians(4):
            raise ValueError("此方向逆解超限，请换方向或先小步调肘")
        return target


class Feedback:
    def __init__(self, node):
        self.node = node
        self.samples = {}
        qos = QoSProfile(depth=1, reliability=ReliabilityPolicy.BEST_EFFORT)
        self.qos = qos
        for key, kind in (
            ("head", JointStateArray),
            ("arm", JointStateArray),
            ("hand", HandStateArray),
            ("mc", McCommonState),
        ):
            topic = (
                "/aima/mc/common/state"
                if key == "mc"
                else f"/aima/hal/joint/{key}/state"
            )
            node.create_subscription(
                kind,
                topic,
                lambda msg, k=key: self.samples.update({k: (time.monotonic(), msg)}),
                qos,
            )

        node.create_subscription(
            JointCommandArray,
            "/aima/hal/joint/arm/command",
            lambda msg: self.samples.update({"drive": (time.monotonic(), msg)}),
            qos,
        )

    def drive(self):
        sample = self.samples.get("drive")
        if sample is None or time.monotonic() - sample[0] > 0.12:
            raise ValueError("缺少最新的运控手臂目标，已阻止发送")
        positions = {j.name: j.position for j in sample[1].joints}
        values = np.array([positions.get(n, np.nan) for n in JOINTS[2:]])
        if not np.isfinite(values).all():
            raise ValueError("运控手臂目标不完整")
        return values

    def read(self):
        for key, limit in (("mc", 0.5), ("head", 0.2), ("arm", 0.15), ("hand", 0.25)):
            if (
                key not in self.samples
                or time.monotonic() - self.samples[key][0] > limit
            ):
                raise ValueError("等待新鲜反馈 " + key)
        msgs = {k: v for k, (_, v) in self.samples.items()}
        if any(msgs[k].state.value for k in ("arm", "head")):
            raise ValueError("头部或双臂驱动状态异常")
        info = msgs["mc"].action_info
        joints = {j.name: j for k in ("head", "arm") for j in msgs[k].joints}
        if any(n not in joints or joints[n].error_code for n in JOINTS):
            raise ValueError("关节反馈缺失或故障")
        hands = msgs["hand"]
        opening = []
        for s in SIDES:
            hand = getattr(hands, s + "_hands")
            if (
                getattr(hands, s + "_hand_type").value != 2
                or len(hand) != 1
                or hand[0].faultcode
                or not 0 <= hand[0].position <= 1
            ):
                raise ValueError("夹爪类型、开度或故障码异常")
            opening.append(hand[0].position)
        q = np.array([joints[n].position for n in JOINTS])
        if not np.isfinite(q).all():
            raise ValueError("无效角度")
        return info.action_desc, info.status.value, q, opening


START_GAP = math.radians(3)


def gap_report(drive, q):
    gap = drive - q[2:]
    i = int(np.argmax(abs(gap)))
    return (f"{JOINTS[i+2]}  运控 {math.degrees(drive[i]):+.2f}°  "
            f"实测 {math.degrees(q[i+2]):+.2f}°  差 {math.degrees(gap[i]):+.2f}°")


class StaticWindow:
    """Local receipt times and paired HAL samples, reset on gaps or motion."""

    def __init__(self, coarse=False):
        self.measured_span = .5 if coarse else .15
        self.rows = []

    def observe(self, fb, q):
        drive = fb.drive()
        stamp = min(fb.samples[k][0] for k in ("arm", "drive"))
        if self.rows and stamp - self.rows[-1][0] > .12:
            self.rows.clear()
        if not self.rows or stamp > self.rows[-1][0]:
            self.rows.append((stamp, np.r_[q[2:], drive]))
        while len(self.rows) > 1 and stamp - self.rows[1][0] >= 1:
            self.rows.pop(0)

    def validate(self, fb, q, *, check_gap=True):
        self.observe(fb, q)
        if len(self.rows) < 12 or self.rows[-1][0] - self.rows[0][0] < 1:
            raise ValueError("需要连续 1 秒双臂反馈，请等待后重试")
        positions = np.stack([row for _, row in self.rows])
        for values, bound, name in ((positions[:, :14], self.measured_span, "实测"),
                                    (positions[:, 14:], .15, "运控")):
            span = np.degrees(np.ptp(values, axis=0))
            i = int(np.argmax(span))
            if span[i] > bound:
                raise ValueError(f"{JOINTS[i+2]} {name}仍在变化，1 秒波动 {span[i]:.2f}°，请等待稳定")
        if check_gap and np.max(abs(positions[:, 14:] - positions[:, :14])) > math.radians(4.5):
            raise ValueError("静态偏差超过滑块上限 4.5°，未发送动作")


class PositionPI:
    """One step, one joint. All positions in radians. No integral across steps."""

    def __init__(self, i, start, target, bias, limits):
        self.i, self.start, self.target = i, start.copy(), target.copy()
        self.bias, self.limits = bias.copy(), limits
        self.integral = self.trim = 0.0
        self.previous = None
        self.direction = np.sign(target[i] - start[i])
        if not .25 <= abs(math.degrees(target[i] - start[i])) <= 2.00001:
            raise ValueError("PI 试验每步 0.25° 至 2°")
        self.last_progress = 0.
        self.best = 0.

    def apply(self, elapsed, duration, desired, q, drive):
        i = self.i
        rad = math.radians
        dt = elapsed - (self.previous or 0.)
        self.previous = elapsed
        if not 0 < dt <= .12:
            raise ValueError("PI 更新间隔异常")
        gap = drive - q[2:]
        if max(abs(gap)) > rad(5) or max(abs(gap - self.bias[2:])) > rad(1.2):
            raise ValueError("运控与实测偏差过大或变化过快，已停止")
        error = self.target[i] - q[i]
        moved = self.direction * (q[i] - self.start[i])
        distance = abs(self.target[i] - self.start[i])
        if moved < -rad(.15) or moved > distance + rad(.2):
            raise ValueError("反向运动或超调，已停止")
        if moved > self.best + rad(.04):
            self.best, self.last_progress = moved, elapsed
        if abs(desired[i] - q[i]) > rad(.25) and elapsed - self.last_progress > .65:
            raise ValueError("关节未持续跟随，停止发送，不追加补偿")
        # Only trim residual error after the trajectory and a settling period.
        if elapsed >= duration + .25 and abs(error) > rad(.1):
            if moved < .35 * distance:
                raise ValueError("实际位移不足，禁止追加补偿")
            cap = min(rad(.5), .3 * distance)
            candidate = self.integral + .65 * error * dt
            raw = .3 * error + candidate
            if abs(raw) <= cap or raw * error < 0:
                self.integral = candidate
            requested = np.clip(raw, -cap, cap)
            rate = rad(.4) * dt
            self.trim += float(np.clip(requested - self.trim, -rate, rate))
        output = desired + self.bias
        output[i] += self.trim
        if not self.limits[i, 0] <= output[i] <= self.limits[i, 1]:
            raise ValueError("PI 指令超出关节限位")
        if abs(output[i] - q[i]) > rad(5):
            raise ValueError("PI 指令与实测偏差超过 5°")
        return output


def stream_start(q, drive, geo):
    """Initialize every arm target from the current drive command."""
    start = q.copy()
    start[2:] = drive
    low, high = geo.limits[2:].T
    if not np.all((drive >= low) & (drive <= high)):
        raise ValueError("当前运控指令超出模型限位")
    return start


def check_sliders(node, fb, pi=False, stream=False):
    """Read-only comparison of HAL targets and encoder positions over one second."""
    window = StaticWindow(coarse=not pi)
    deadline = time.monotonic() + 5
    rows = []
    reason = "等待反馈"
    while time.monotonic() < deadline:
        rclpy.spin_once(node, timeout_sec=.02)
        try:
            mode, status, q, _ = fb.read()
            drive = fb.drive()
        except ValueError as exc:
            reason = str(exc)
            rows.clear()
            continue
        if (mode, status) != (URS, 100):
            raise ValueError(f"当前 {mode} 状态 {status}，未执行 URS 偏差检查")
        window.observe(fb, q)
        stamp = fb.samples["arm"][0]
        if rows and stamp - rows[-1][0] < .05:
            continue
        rows.append((stamp, drive - q[2:]))
        if stamp - rows[0][0] < 1:
            continue
        diff = np.degrees([row[1] for row in rows])
        commands = {j.name: j for j in fb.samples["drive"][1].joints}
        print(f"只读采样 {len(rows)} 帧 · 角度单位 ° · 差值为运控减实测")
        print("关节                         当前运控   实测     差值    采样差值范围     刚度    阻尼")
        for i, name in enumerate(JOINTS[2:]):
            c = commands[name]
            print(f"{name:27} {math.degrees(drive[i]):7.2f} {math.degrees(q[i+2]):7.2f}"
                  f" {diff[-1,i]:+7.2f} [{diff[:,i].min():+6.2f},{diff[:,i].max():+6.2f}]"
                  f" {c.stiffness:7.2f} {c.damping:6.2f}")
        if stream:
            stream_start(q, drive, Geometry())
            print("持续发送模式 · 反馈检查通过，未发布指令")
            return
        initial_offset(fb, q, mode, Geometry(), window)
        print(("PI" if pi else "目视粗调") + " 静态偏差检查通过，未检测碰撞。")
        return
    raise ValueError("未取得连续 1 秒反馈 · " + reason)


def initial_offset(fb, q, mode, geo, window=None):
    offset = np.zeros_like(q)
    if mode == URS:
        drive = fb.drive()
        offset[2:] = drive - q[2:]
        if window is not None:
            window.validate(fb, q)
        elif max(abs(offset)) > START_GAP:
            raise ValueError("启动偏差超过本程序 3° 阈值，未发送本次动作\n" + gap_report(drive, q))
        if np.any(drive < geo.limits[2:, 0]) or np.any(drive > geo.limits[2:, 1]):
            raise ValueError("当前运控目标超出模型限位，禁止发送")
    return offset


def describe(geo, q):
    lines = [f"头部偏航 {np.degrees(q[0]):+.1f}°   俯仰 {np.degrees(q[1]):+.1f}°"]
    for side, name in enumerate(("左", "右")):
        p, _ = geo.pose(q, side)
        lines.append(
            f"{name}夹爪基座 XYZ  {p[0] * 1000:+.0f}   {p[1] * 1000:+.0f}   {p[2] * 1000:+.0f} mm"
        )
    return "\n".join(lines)


def command(q, opening, mode, seq, stamp):
    msg = UpperBodyCommandArray()
    msg.header.frame_id = "mc_upper_body"
    msg.header.sequence = seq
    msg.header.stamp = stamp
    msg.source = "x2_table_pose"
    msg.head_pos = q[:2].tolist()
    msg.arm_pos = q[2:].tolist()
    if mode == URS:
        msg.hand_sub_mode = UpperBodyCommandArray.HAND_CLAW_OPEN_CLOSE
        msg.hand_pos = opening
    return msg


def base_shift(geo, side, origin, target):
    delta = 1000 * (geo.pose(target, side)[0] - geo.pose(origin, side)[0])
    return f"{'左右'[side]}夹爪基座估算  X {delta[0]:+.1f}  Y {delta[1]:+.1f}  Z {delta[2]:+.1f} mm"


def stream_duration(start, target, peak_speed):
    # Cubic smoothstep has peak slope 1.5. All 14 axes share the same clock.
    distance = np.degrees(np.max(np.abs(target[2:] - start[2:])))
    return max(.6, 1.5 * distance / peak_speed)


class JointTargets:
    """Independent drafts. Only an explicit send snapshots them into a command."""

    def __init__(self, parent, note, geo, busy, send):
        import tkinter as tk

        self.note, self.geo, self.busy = note, geo, busy
        self.inputs, self.measured, self.entries = {}, {}, {}
        self.speed = tk.DoubleVar(value=5)
        self.controls = []
        self.origin = None
        self.count = 0
        self.duration = 0.
        self.last = 0.
        bg = "#142330"
        table = tk.Frame(parent, bg=bg)
        table.pack()
        names = ("肩俯仰", "肩侧摆", "肩旋转", "肘屈伸", "腕偏航", "腕俯仰", "腕旋转")
        for side, sl in enumerate(SLICES):
            box = tk.LabelFrame(table, text="左右"[side] + "臂  ·  角度 °",
                                bg=bg, fg="#76eed2", padx=8, pady=4)
            box.grid(row=0, column=side, padx=5)
            for col, title in enumerate(("关节", "限位", "实测", "目标")):
                tk.Label(box, text=title, bg=bg, fg="#a9c6da").grid(row=0, column=col)
            for row, name in enumerate(names, 1):
                i = sl.start + row - 1
                lo, hi = np.round(np.degrees(geo.limits[i]), 1)
                tk.Label(box, text=name, bg=bg, fg="white").grid(row=row, column=0)
                tk.Label(box, text=f"{lo:g} ～ {hi:g}", width=16, bg=bg,
                         fg="#a9c6da").grid(row=row, column=1)
                label = self.measured[i] = tk.Label(box, width=8, text="—", bg=bg, fg="white")
                label.grid(row=row, column=2)
                field = self.inputs[i] = tk.StringVar()
                entry = self.entries[i] = tk.Entry(
                    box, width=9, justify="right", textvariable=field, fg="#76eed2",
                    bg="#223b50", insertbackground="white", disabledbackground=bg,
                    disabledforeground="#76eed2", font=("Sans", 12))
                entry.grid(row=row, column=3, pady=3)
                for key in ("<Return>", "<KP_Enter>"):
                    entry.bind(key, self.next_field)
                field.trace_add("write", self.preview)
                self.controls.append(entry)
        line = tk.Frame(parent, bg=bg)
        line.pack(pady=6)
        tk.Label(line, text="峰值速度 °/秒", bg=bg, fg="white").pack(side="left")
        for speed in (2.5, 5, 7.5):
            button = tk.Radiobutton(line, text=str(speed), variable=self.speed,
                                    value=speed, indicatoron=False, width=4,
                                    selectcolor="#76eed2")
            button.pack(side="left", padx=2)
            self.controls.append(button)
        clear = tk.Button(line, text="清空输入", command=self.clear)
        clear.pack(side="left", padx=6)
        self.controls.append(clear)
        if send:
            button = tk.Button(line, text="开始持续发送", bg="#76eed2", command=lambda: send(URS))
            button.pack(side="left")
            self.controls.append(button)
        self.preview()

    def next_field(self, event):
        fields = list(self.entries.values())
        fields[(fields.index(event.widget) + 1) % len(fields)].focus_set()
        return "break"

    def angles(self):
        result = {}
        for i, field in self.inputs.items():
            raw = field.get().strip().replace("−", "-")
            if not raw:
                continue
            lo, hi = np.round(np.degrees(self.geo.limits[i]), 1)
            if not re.fullmatch(r"[+-]?(?:[0-9]{1,3}(?:[.][0-9]?)?|[.][0-9])", raw) or not lo <= float(raw) <= hi:
                raise ValueError(f"{JOINTS[i]} 请填写 {lo:g}° 到 {hi:g}°，最多一位小数")
            result[i] = float(np.clip(math.radians(float(raw)), *self.geo.limits[i]))
        return result

    def preview(self, *_):
        try:
            n = len(self.angles())
            self.note.configure(text=f"已填写 {n} 个关节 · 未发送 · 留空保持原运控目标")
        except ValueError as err:
            self.note.configure(text=str(err))

    def clear(self):
        if not self.busy():
            for field in self.inputs.values():
                field.set("")

    def plan(self, start, q):
        values = self.angles()
        if not values:
            raise ValueError("请至少输入一个关节角度")
        goal = start.copy()
        for i, angle in values.items():
            goal[i] = angle
        self.origin = q.copy()
        self.count = len(values)
        self.duration = stream_duration(start, goal, self.speed.get())
        return goal

    def lock(self, locked):
        state = "disabled" if locked else "normal"
        for widget in self.controls:
            if widget["state"] != state:
                widget.configure(state=state)

    def update(self, q):
        self.lock(bool(self.busy()))
        now = time.monotonic()
        if q is not None and now - self.last < .1:
            return
        self.last = now
        for i, label in self.measured.items():
            label.configure(text="—" if q is None else f"{math.degrees(q[i]):+.1f}")


def coarse_check(start, desired, q, drive, bias, selected):
    """Stop on a stalled axis or growing drive gap, without chasing residual error."""
    if max(abs(drive - q[2:])) > math.radians(5.5):
        raise ValueError("运控与实测偏差超过 5.5°，已停止发送")
    if max(abs(drive - q[2:] - bias[2:])) > math.radians(2.5):
        raise ValueError("运动中运控偏差变化过大，已停止发送")
    wanted = desired[selected] - start[selected]
    moved = q[selected] - start[selected]
    if abs(wanted) > math.radians(1) and moved / wanted < .2:
        raise ValueError("选中关节未跟随，已停止发送")


def coarse_arrived(target, q, selected, ratio):
    errors = np.abs(np.degrees(target[2:] - q[2:]))
    return (ratio >= .6 and errors[selected-2] <= 2.0 + 1e-9
            and np.max(np.delete(errors, selected-2)) <= .6)


def run(node, fb, geo, live, pitch_enabled=False, sliders=False):
    import tkinter as tk
    from tkinter import messagebox

    stream = sliders
    win = tk.Tk()
    win.title(("X2 双臂角度控制 · " if sliders else "X2 桌前调姿 · ") + ("真机控制" if live else "只读预演"))
    win.configure(bg="#142330", padx=12, pady=5)

    def text(label):
        widget = tk.Label(
            win,
            text=label,
            bg="#142330",
            fg="#d8efff",
            font=("Sans", 12),
            justify="left",
            anchor="w",
        )
        widget.pack(fill="x", pady=1)
        return widget

    def button(parent, name, fn):
        tk.Button(parent, text=name, command=fn, padx=6, pady=3).pack(
            side="left", padx=3, pady=2
        )

    def row():
        line = tk.Frame(win, bg="#142330")
        line.pack(anchor="w")
        return line

    text(
        "真机控制 · 请确保空爪、站稳、桌边净空"
        if live
        else "只读预演 · 不发送指令"
    )
    current = text("等待机器人反馈")
    text("躯干坐标系  X 向前  Y 向左  Z 向上  ·  位置为夹爪安装基座")
    note = text("方向键只累计，切换模式后点执行" if live else "方向键只累计，不发送")
    preview = text("")
    panel = None
    if sliders:
        current.configure(height=4)
        note.configure(height=3)
        preview.pack_forget()
        note.configure(text="请填写要调整的关节角度")
    preview.configure(height=6, anchor="nw")
    history = []
    paths = {HO: [], URS: []}
    remaining = []
    pub = None
    transition = None
    motion = None
    last_publish = None
    seq = 0
    closing = False
    client = (
        node.create_client(SetMcAction, "/aimdk_5Fmsgs/srv/SetMcAction")
        if live
        else None
    )

    def stop(reason):
        nonlocal motion, pub, last_publish
        last_publish = None
        remaining.clear()
        motion = None
        if stream:
            panel.lock(False)
        if pub is not None:
            node.destroy_publisher(pub)
            pub = None
        note.configure(text=reason)

    def check_source():
        if node.count_publishers(TOPIC) > int(pub is not None):
            raise ValueError("已有其他上体指令发布者，请先停止它")

    def change(target):
        nonlocal transition
        if motion or transition:
            return
        try:
            mode, status, _, _ = fb.read()
            check_source()
            if status != 100 or (mode, target) not in (
                (SD, HO),
                (SD, URS),
                (HO, SD),
                (URS, SD),
            ):
                raise ValueError("请按 SD → HO 或 SD → URS 切换，等待状态 100")
            if not client.service_is_ready():
                raise ValueError("模式服务未就绪")
            if not messagebox.askokcancel(
                "切换真机模式",
                f"{mode} → {target}\n切换可能改变当前姿态。确认双臂与桌面、人员留有净空？",
            ):
                return
            # Re-read after the modal dialog, which pauses ROS callbacks.
            for _ in range(10):
                rclpy.spin_once(node, timeout_sec=0.002)
            if fb.read()[:2] != (mode, 100):
                raise ValueError("模式变化，请重新确认")
            check_source()
            req = SetMcAction.Request()
            req.header.stamp = node.get_clock().now().to_msg()
            req.source = "x2_table_pose"
            req.command.action_desc = target
            transition = (client.call_async(req), target, time.monotonic() + 6)
            note.configure(text="等待模式反馈 " + target)
        except ValueError as err:
            note.configure(text=str(err))

    def show_plan():
        lines = []
        for key, section in ((HO, slice(0, 1)), (URS, slice(1, 3))):
            if paths[key]:
                target = paths[key][-1]
                lines.extend(describe(geo, target).splitlines()[section])
                if key == URS:
                    for i, name in enumerate(("左", "右")):
                        angles = np.degrees(target[SLICES[i]][3:])
                        lines.append(
                            f"{name}肘 / 腕偏航、俯仰、旋转   "
                            + "  ".join(f"{v:+.1f}°" for v in angles)
                        )
        preview.configure(
            text=f"待执行   头部 {len(paths[HO])} 步   双臂 {len(paths[URS])} 步\n"
            + "\n".join(lines)
        )

    distance = tk.IntVar(value=10)
    angle = tk.IntVar(value=2)

    def step(q, index, sign, side, offset, amount):
        points = []
        if side is not None and index is not None and index < 3:
            target = q
            for _ in range(amount // 5):
                target = geo.translate(
                    target, side, np.eye(3)[index] * sign * 0.005, offset
                )
                points.append(target)
        else:
            target = q.copy()
            joint = index if side is None else SLICES[side].start + index
            target[joint] += math.radians(sign * amount)
            if (
                side is None
                and not pitch_enabled
                and (index == 1 or abs(target[0]) > math.radians(20))
            ):
                raise ValueError("当前头部仅启用左右转，范围 ±20°")
            points.append(target)
        sl = slice(0, 2) if side is None else slice(2, 16)
        goal = (target + offset)[sl]
        low, high = geo.limits[sl].T
        if np.any(target[sl] < np.minimum(q[sl], low) - 1e-9) or np.any(
            target[sl] > np.maximum(q[sl], high) + 1e-9
        ):
            raise ValueError("此方向会加大实测关节越限")
        if np.any(goal < geo.limits[sl, 0]) or np.any(goal > geo.limits[sl, 1]):
            raise ValueError("超出 URDF 关节限位")
        return points

    def plan(index, sign, side=None):
        if motion or transition:
            note.configure(text="执行或切换中，未追加动作")
            return
        try:
            mode, _, q, _ = fb.read()
            key = HO if side is None else URS
            path = paths[key]
            if len(path) >= 10:
                raise ValueError("每组最多累计 10 步，请先执行或撤销")
            if not path:
                offsets[key] = initial_offset(fb, q, mode if key == URS else HO, geo)
            amount = (
                2 if side is None else (distance.get() if index < 3 else angle.get())
            )
            if side is not None:
                cost = sum(
                    a / (5 if i < 3 else 2)
                    for group, i, _, _, a in history
                    if group == URS
                )
                if cost + amount / (5 if index < 3 else 2) > 10:
                    raise ValueError("本批累计上限为 50 mm 或 20°，混合动作按比例折算")
            target = step(
                path[-1] if path else q, index, sign, side, offsets[key], amount
            )[-1]
            if not path:
                origins[key] = q.copy()
            path.append(target)
            history.append((key, index, sign, side, amount))
            show_plan()
            note.configure(
                text="已累计，尚未发送 · "
                + ("头部用 HO" if key == HO else "双臂用 URS")
            )
        except ValueError as err:
            note.configure(text=str(err))

    origins = {}
    offsets = {}
    bias = None
    measured_start = None
    segment = None

    def reset(undo=False):
        if motion:
            return
        if undo and history:
            key, *_ = history.pop()
            paths[key].pop()
        elif not undo:
            history.clear()
            for path in paths.values():
                path.clear()
        show_plan()
        note.configure(text="已撤销上一步" if undo else "已清空，下次从实测姿态开始")

    def execute(key):
        nonlocal motion, pub, bias, segment
        if motion or transition:
            return
        try:
            mode, status, q, opening = fb.read()
            if not panel and not paths[key]:
                raise ValueError("请先添加目标")
            if (mode, status) != (key, 100):
                raise ValueError("请先切换到 " + key + "，等待状态 100")
            check_source()
            # Rebuild from current feedback so the inactive side never jumps
            # back to a posture recorded before a mode change.
            start = q
            if stream:
                start = stream_start(q, fb.drive(), geo)
                goal = panel.plan(start, q)
                bias = np.zeros_like(q)
                route = [([goal], None, None)]
            else:
                bias = initial_offset(fb, q, mode, geo)
                actual = q
                route = []
                for group, index, sign, side, amount in history:
                    if group == key:
                        points = step(actual, index, sign, side, bias, amount)
                        actual = points[-1]
                        route.append((points, side, index))
                sl = slice(0, 2) if key == HO else slice(2, 16)
                if max(abs(q[sl] - origins[key][sl])) > math.radians(0.5):
                    origins[key] = q.copy()
                    offsets[key] = bias
                    paths[key] = [points[-1] for points, _, _ in route]
                    show_plan()
                    raise ValueError("起点已变，目标已重算。请核对后再点执行")
            pub = node.create_publisher(UpperBodyCommandArray, TOPIC, fb.qos)
            segment = route[0]
            motion = (key, start, segment[0][-1], opening, time.monotonic(), None)
            if stream:
                panel.lock(True)
            remaining.extend(route[1:])
            paths[key].clear()
            history[:] = [item for item in history if item[0] != key]
            show_plan()
            note.configure(text="等待运控订阅" if stream else f"等待运控订阅 · 共 {len(route)} 步")
        except ValueError as err:
            note.configure(text=str(err))

    if not sliders:
        line = row()
        button(line, "撤销一步", lambda: reset(True))
        button(line, "清空目标", reset)
        if live:
            button(line, "执行头部", lambda: execute(HO))
            button(line, "执行双臂", lambda: execute(URS))
        show_plan()

    if live:
        line = row()
        modes = [(SD, "SD 站立"), (URS, "URS 上肢控制")]
        if not sliders:
            modes.insert(0, (HO, "HO 头部"))
        for key, name in modes:
            button(line, name, lambda k=key: change(k))
        button(line, "停止发送", lambda: cancel())
    if stream:
        text("回车或 Tab 换框 · 多个关节同时发送 · 停止后保留输入")
        panel = JointTargets(win, note, geo, lambda: motion or transition, execute if live else None)
    else:
        text(
            "头部 · 每次 2°" if pitch_enabled else "头部 · 每次 2° · 俯仰未启用（需焕新版）"
        )
        line = row()
        for title, i, sign in [
            ("左转", 0, 1),
            ("右转", 0, -1),
            ("低头", 1, 1),
            ("抬头", 1, -1),
        ]:
            if i == 0 or pitch_enabled:
                button(line, title, lambda j=i, d=sign: plan(j, d))
        line = row()
        for label, var, values in [
            ("平移 mm", distance, (5, 10, 15)),
            ("转动 °", angle, (2, 4)),
        ]:
            tk.Label(line, text=label, bg="#142330", fg="white").pack(side="left")
            for v in values:
                tk.Radiobutton(
                    line,
                    text=str(v),
                    value=v,
                    variable=var,
                    indicatoron=False,
                    selectcolor="#63e6b4",
                    width=3,
                ).pack(side="left", padx=2)
        for side, title in enumerate(("左臂", "右臂")):
            text(title)
            line = row()
            for i, pair in enumerate(
                [
                    ("后退", "前伸"),
                    ("向右", "向左"),
                    ("下降", "上升"),
                    ("屈肘", "伸肘"),
                    ("腕偏航 −", "腕偏航 +"),
                    ("腕俯仰 −", "腕俯仰 +"),
                    ("腕旋转 −", "腕旋转 +"),
                ]
            ):
                if i == 4:
                    line = row()
                for sign, name in zip((-1, 1), pair):
                    button(line, name, lambda j=i, d=sign, s=side: plan(j, d, s))
    text("Esc 停止发送  ·  退出不会自动切换模式  ·  未检测桌面碰撞")

    def tick():
        nonlocal motion, seq, transition, last_publish, measured_start, segment
        if closing or not rclpy.ok():
            stop("退出")
            win.destroy()
            return
        for _ in range(8):
            rclpy.spin_once(node, timeout_sec=0)
        now = time.monotonic()
        try:
            mode, status, q, opening = fb.read()
            if panel:
                panel.update(q)
            current.configure(
                text=f"{mode}  状态 {status}   左右开度 {opening[0]:.2f} / {opening[1]:.2f}\n"
                + describe(geo, q)
            )
            if transition:
                future, expected, deadline = transition
                if now > deadline:
                    transition = None
                    raise ValueError("切换超时，请核对当前模式")
                if future.done():
                    if future.exception() or future.result().response.status.value != 1:
                        transition = None
                        raise ValueError("运控拒绝切换，请重新检查模式")
                    if (mode, status) == (expected, 100):
                        transition = None
                        note.configure(text="切换完成 " + mode)
            if motion:
                required, start, target, grip, created, begin = motion
                check_source()
                if (mode, status) != (required, 100) or np.max(
                    np.abs(np.array(grip) - opening)
                ) > 0.05:
                    raise ValueError("模式或夹爪反馈变化，已停止")
                if mode == URS:
                    drive = fb.drive()
                    if begin is None and max(
                        abs(drive - (start + bias)[2:])
                    ) > math.radians(0.25):
                        raise ValueError("运控目标仍在变化，已停止")
                if begin is None:
                    original = panel.origin if stream else start
                    if now - created > 2 or max(abs(q - original)) > math.radians(1):
                        raise ValueError("订阅超时或起始姿态变化，已取消")
                    if pub.get_subscription_count():
                        measured_start = q.copy()
                        motion = (mode, start, target, grip, created, now)
                        note.configure(text="持续发送中" if stream else f"正在发送 · 剩余 {len(remaining) + 1} 步")
                else:
                    if (
                        now - (last_publish or begin) > 0.12
                        or not pub.get_subscription_count()
                    ):
                        raise ValueError("指令间隔过长或运控断开，停止发送")
                    last_publish = now
                    points, side, index = segment
                    # One smooth time profile across the intermediate 5 mm IK solutions.
                    duration = panel.duration if stream else 1.2 * len(points)
                    if side is not None and (index is None or index >= 3):
                        duration = max(
                            duration, math.degrees(max(abs(target - start))) * 0.6
                        )
                    t = min((now - begin) / duration, 1.0)
                    progress = t * t * (3 - 2 * t) * len(points)
                    part = min(int(progress), len(points) - 1)
                    origin = start if part == 0 else points[part - 1]
                    desired = origin + (points[part] - origin) * (progress - part)
                    sl = slice(0, 2) if mode == HO else slice(2, 16)
                    if stream and t >= 1:
                        desired = target
                    if not stream and max(abs(q[sl] - desired[sl])) > math.radians(3):
                        raise ValueError("跟踪偏差过大，停止发送")
                    # Use the robot clock from fresh HAL feedback, avoiding host clock skew.
                    stamp = fb.samples["arm"][1].header.stamp
                    output = desired + bias
                    pub.publish(command(output, grip, mode, seq, stamp))
                    seq += 1
                    if stream:
                        phase = f"同步过渡 {t:.0%}" if t < 1 else "持续发送目标"
                        note.configure(text=f"{phase} · {panel.count} 个关节 · Esc 停发")
                    elif now - begin >= duration + 0.4:
                        error = math.degrees(max(abs(q[sl] - target[sl])))
                        delta = target[sl] - start[sl]
                        axis = int(np.argmax(abs(delta)))
                        requested = math.degrees(delta[axis])
                        measured = math.degrees(q[sl][axis] - measured_start[sl][axis])
                        if abs(requested) < 1e-6:
                            raise ValueError("目标变化过小，已停止发送")
                        ratio = measured / requested
                        detail = f"{JOINTS[sl][axis]} 计划 {requested:+.2f}° 实测 {measured:+.2f}°"
                        position_error = 0.0
                        if side is not None and index is not None and index < 3:
                            measured_xyz = geo.pose(q, side)[0]
                            moved = (
                                measured_xyz - geo.pose(measured_start, side)[0]
                            ) * 1000
                            position_error = (
                                np.linalg.norm(measured_xyz - geo.pose(target, side)[0])
                                * 1000
                            )
                            detail += f" · 基座{'XYZ'[index]} {moved[index]:+.1f} mm"
                        if (
                            mode == URS
                            and (error > .6 or ratio < .35 or position_error > 2)
                            and now - begin < duration + 1.2
                        ):
                            note.configure(text=f"等待关节稳定 · 误差 {error:.2f}°")
                            return win.after(19, tick)
                        if mode == URS:
                            applied = math.degrees(
                                drive[axis] - (start + bias)[2 + axis]
                            )
                            detail += f" 运控 {applied:+.2f}°"
                            if applied / requested < 0.35:
                                print(detail, flush=True)
                                raise ValueError(f"运控未跟随，已停止 · {detail}")
                        print(detail, flush=True)
                        if ratio < 0.35:
                            raise ValueError(f"关节未跟随，已停止 · {detail}")
                        if position_error > 2.0:
                            raise ValueError(
                                f"基座目标偏差 {position_error:.1f} mm，已停止\n{detail}"
                            )
                        if remaining and error <= 0.6:
                            segment = remaining.pop(0)
                            measured_start = q.copy()
                            motion = (
                                mode,
                                target,
                                segment[0][-1],
                                grip,
                                created,
                                now,
                            )
                            note.configure(
                                text=f"正在发送 · 剩余 {len(remaining) + 1} 步"
                            )
                        elif error > .6:
                            stop(f"未完全到位 · 最大误差 {error:.2f}° > 0.6°，已停止发送\n{detail}")
                        else:
                            stop(f"执行结束 · 最大角误差 {error:.2f}°\n{detail}")
        except ValueError as err:
            if motion:
                stop(str(err))
            if panel:
                panel.update(None)
            current.configure(text=str(err))
            note.configure(text=str(err))
        # Include callback work in the nominal 20 ms publication period.
        delay = max(1, round((last_publish + .020 - time.monotonic()) * 1000)) if motion and last_publish else 35
        win.after(delay, tick)

    def close(*_):
        nonlocal closing
        closing = True

    win.protocol("WM_DELETE_WINDOW", close)
    def cancel(*_):
        stop("已停止发送")

    win.bind("<Escape>", cancel)
    win.bind("<Control-c>", close)
    signal.signal(signal.SIGINT, close)
    signal.signal(signal.SIGTERM, close)
    tick()
    win.mainloop()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--live", action="store_true")
    modes.add_argument("--check", action="store_true")
    parser.add_argument(
        "--head-pitch", action="store_true", help="仅已确认支持俯仰的焕新版使用"
    )
    parser.add_argument("--sliders", action="store_true", help="双臂多关节角度输入")
    args = parser.parse_args()
    geo = Geometry()
    rclpy.init(args=[])
    node = rclpy.create_node("x2_table_pose")
    try:
        fb = Feedback(node)
        if args.check and args.sliders:
            return check_sliders(node, fb, stream=True)
        if args.check:
            end = time.monotonic() + 5
            while time.monotonic() < end:
                rclpy.spin_once(node, timeout_sec=0.05)
                if len(fb.samples) == 5:
                    mode, status, q, opening = fb.read()
                    print(mode, status, opening, describe(geo, q), sep="\n")
                    bias = initial_offset(fb, q, mode, geo)
                    print("运控目标减实测 (°)", np.degrees(bias[2:]).round(2))
                    for side in range(2):
                        for axis in np.eye(3):
                            for sign in (-1, 1):
                                geo.translate(q, side, axis * sign * 0.005, bias)
                    print("双臂 12 个平移方向的 5 mm 逆解通过")
                    for side in range(2):
                        for axis in range(3):
                            for sign in (-1, 1):
                                pos = q.copy()
                                reachable = 0
                                for _ in range(3):
                                    try:
                                        pos = geo.translate(
                                            pos,
                                            side,
                                            np.eye(3)[axis] * sign * 0.005,
                                            bias,
                                        )
                                    except ValueError:
                                        break
                                    reachable += 5
                                print("左右"[side], "XYZ"[axis], sign * reachable, "mm")
                    return
            parser.exit(1, "状态不全，请检查 ROS 2 连接\n")
        run(node, fb, geo, args.live, args.head_pitch, sliders=args.sliders)
    except ValueError as exc:
        parser.exit(1, str(exc) + "\n")
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == "__main__":
    main()
