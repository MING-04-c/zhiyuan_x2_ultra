"""Bounded body-relative placement with leg odometry; no navigation goal."""
import json
import math
import signal
import sys
import time

import numpy as np
import rclpy
from aimdk_msgs.msg import McInputAction, McLocomotionVelocity
from aimdk_msgs.srv import SetMcInputSource
from nav_msgs.msg import Odometry
from rclpy.qos import qos_profile_sensor_data
from rclpy.time import Time
from scipy.spatial.transform import Rotation
from tf2_ros import Buffer, TransformListener, TransformException

from grasp_capture import matrix, odom_pose
from grasp_geometry import rigid
from plan_wrist_observation import Feedback, SD, TOPIC, URS, SetMcAction

WALK = "LOCOMOTION_DEFAULT"
VELOCITY = "/aima/mc/locomotion/velocity"
SOURCE = "x2.pick_alignment"
MAX_DISPLACEMENT_M = .200
MAX_YAW_DEG = 30
MAX_AXIS_DEVIATION_M = .060
MAX_AXIS_OVERSHOOT_M = .030
ALIGNMENT_TOLERANCE_M = .040
# Project start commands (forward, lateral), in m/s, clipped to live mode bounds.
START_SPEED_MPS = (.10, .80)
# Once walking, slow down as the axis approaches its target.
ALIGNMENT_CAP_MPS = .08
LATERAL_FOLLOW_MPS = .80
ALIGNMENT_GAIN_PER_S = 2.0
AXIS_TIMEOUT_S = 10.0


def displacement(world_from_start, world_from_now):
    forward = world_from_start[:2, 0].copy()
    forward /= np.linalg.norm(forward)
    left = np.array([-forward[1], forward[0]])
    delta = world_from_now[:2, 3] - world_from_start[:2, 3]
    return np.array([forward @ delta, left @ delta])


def correction(target, side):
    if side not in ("left", "right"):
        raise ValueError("未知腕侧")
    target = np.asarray(target, dtype=float)
    if target.shape != (3,) or not np.isfinite(target).all() or target[0] <= 0:
        raise ValueError("无效定位目标")
    delta = target[:2] - [.50, .22 if side == "left" else -.22]
    delta[np.abs(delta) <= .015] = 0.
    # Limit the requested translation to 45 mm.
    return delta * min(1., .045 / max(np.linalg.norm(delta), 1e-9))


def offset_mm(vector):
    return f"前 {vector[0]*1000:+.1f} 左 {vector[1]*1000:+.1f} mm"


class Base:
    def __init__(self, node):
        self.node = node
        self.feedback = Feedback(node)
        self.buffer = Buffer()
        self.listener = TransformListener(self.buffer, node)
        self.odom = None
        node.create_subscription(Odometry, "/aima/mc/leg_odometry", self.receive, qos_profile_sensor_data)
        self.publisher = None
        self.rc_zero_since = self.rc_last = None
        self.acquired_source = False
        node.create_subscription(McLocomotionVelocity, VELOCITY, self.observe_rc, qos_profile_sensor_data)
        self.mode_client = node.create_client(SetMcAction, "/aimdk_5Fmsgs/srv/SetMcAction")
        self.source_client = node.create_client(SetMcInputSource, "/aimdk_5Fmsgs/srv/SetMcInputSource")

    def receive(self, msg):
        stamp = Time.from_msg(msg.header.stamp).nanoseconds
        if self.odom is None or stamp > self.odom[1]:
            self.odom = (time.monotonic(), stamp, msg)

    def spin(self):
        start = time.monotonic()
        for _ in range(24):
            rclpy.spin_once(self.node, timeout_sec=.0005)
        time.sleep(max(0., .02 - (time.monotonic()-start)))

    def pose(self):
        if self.odom is None or time.monotonic() - self.odom[0] > .20:
            raise ValueError("腿部里程计未更新")
        received, stamp, msg = self.odom
        self.feedback.read()
        arm_stamp = Time.from_msg(self.feedback.samples["arm"][1].header.stamp).nanoseconds
        if msg.header.frame_id != self.frame or abs(arm_stamp-stamp) > 250_000_000:
            raise ValueError("腿部里程计坐标系或采样时间异常")
        return odom_pose(msg, self.buffer)

    def ankle_positions(self, torso):
        # Keep the odometry sample fixed while its matching joint TF arrives.
        stamp = Time(nanoseconds=self.odom[1])
        deadline = self.odom[0] + .20
        while True:
            try:
                feet = np.array([
                    (torso @ matrix(self.buffer, "torso_link", side + "_ankle_roll_link", stamp))[:3, 3]
                    for side in ("left", "right")
                ])
                if not np.isfinite(feet).all():
                    raise ValueError("双踝坐标无效")
                return feet
            except TransformException as exc:
                if time.monotonic() >= deadline:
                    raise ValueError(f"双踝与里程计未同步 · {exc}") from exc
                self.spin()
                self.drive_state()
                if self.publisher is not None:
                    self.velocity()

    def robot_stamp(self):
        # ROS feedback uses the controller clock, which can differ from Docker.
        received, stamp, _ = self.odom
        return Time(nanoseconds=stamp + int((time.monotonic()-received)*1e9)).to_msg()

    def switch(self, target):
        mode, status = self.feedback.read()[:2]
        if (mode, status) == (target, 100):
            return
        if status != 100 or (mode, target) not in ((URS, SD), (SD, URS)):
            raise ValueError(f"无法从 {mode} {status} 进入 {target}")
        if self.node.count_publishers(TOPIC):
            raise ValueError("已有上肢指令发布者")
        if not self.mode_client.wait_for_service(timeout_sec=1):
            raise ValueError("运控服务不可用")
        req = SetMcAction.Request()
        req.header.stamp = self.robot_stamp()
        req.source = SOURCE
        req.command.action_desc = target
        future = self.mode_client.call_async(req)
        deadline = time.monotonic()+8
        while time.monotonic() < deadline:
            self.spin()
            if future.done():
                if future.exception():
                    raise ValueError(f"{mode} → {target} 服务调用失败 · {future.exception()}")
                response = future.result().response
                if response.status.value != 1 or response.header.code != 0:
                    detail = response.message.strip().replace("\n", " ") or "控制器未附说明"
                    raise ValueError(f"{mode} → {target} 被拒绝 · code={response.header.code} "
                                     f"status={response.status.value} · {detail}")
                if self.feedback.read()[:2] == (target, 100):
                    return
        raise ValueError(f"等待 {target} 状态超时")

    def source(self, action):
        if not self.source_client.wait_for_service(timeout_sec=1):
            raise ValueError("速度输入源服务不可用")
        req = SetMcInputSource.Request()
        req.request.header.stamp = self.robot_stamp()
        req.action.value = action
        req.input_source.name = SOURCE
        req.input_source.priority = 40
        req.input_source.timeout = 200
        future = self.source_client.call_async(req)
        rclpy.spin_until_future_complete(self.node, future, timeout_sec=1.)
        if not future.done() or future.result().response.header.code != 0:
            raise ValueError(f"局部定位速度源操作失败 {action}")

    def velocity(self, axis=0, speed=0.):
        msg = McLocomotionVelocity()
        msg.header.stamp = self.robot_stamp()
        msg.source = SOURCE
        msg.forward_velocity = speed if axis == 0 else 0.
        msg.lateral_velocity = speed if axis == 1 else 0.
        self.publisher.publish(msg)

    def axis_speed(self, axis, direction, remaining, *, starting=False, following=False):
        speed_status = self.feedback.samples["mc"][1].speed_status
        bounds = speed_status.forward_bounds if axis == 0 else speed_status.lateral_bounds
        low, high = bounds.min_value, bounds.max_value
        if not (math.isfinite(low) and math.isfinite(high) and low <= 0 <= high):
            raise ValueError(f"运控速度范围异常 [{low}, {high}] m/s")
        available = high if direction > 0 else -low
        if speed_status.speed_mode.value == 0 or available <= 0:
            raise ValueError(f"当前运控模式不允许该方向移动 · 速度范围 [{low}, {high}] m/s")
        if starting:
            requested = START_SPEED_MPS[axis]
        elif axis == 1 and following:
            requested = LATERAL_FOLLOW_MPS
        else:
            requested = min(ALIGNMENT_CAP_MPS, max(.02, ALIGNMENT_GAIN_PER_S * remaining))
        return float(direction * min(available, requested))

    def observe_rc(self, msg):
        if msg.source != "rc":
            return
        now = time.monotonic()
        if any(v != 0 for v in (msg.forward_velocity, msg.lateral_velocity, msg.angular_velocity)):
            self.rc_zero_since = None
        elif self.rc_zero_since is None or now - self.rc_last > .1:
            self.rc_zero_since = now
        self.rc_last = now

    def drive_state(self):
        mode, status = self.feedback.read()[:2]
        active = self.feedback.samples["mc"][1].input_source.name
        if self.node.count_publishers(TOPIC):
            raise ValueError("对位期间出现其他上肢指令发布者")
        if active == SOURCE:
            self.acquired_source = True
        idle_rc = False
        if active == "rc" and not self.acquired_source and self.rc_zero_since is not None:
            now = time.monotonic()
            timeout_ms = self.feedback.samples["mc"][1].input_source.timeout
            idle_rc = (timeout_ms > 0 and now - self.rc_last <= .1
                       and now - self.rc_zero_since > timeout_ms / 1000.)
        if active and active != SOURCE and not idle_rc:
            raise ValueError(f"速度输入源已被 {active} 占用，已中止对位")
        if mode not in (SD, WALK) or status not in (100, 200):
            raise ValueError(f"对位期间运控状态异常 · {mode} {status}")
        return mode, status

    @staticmethod
    def checked_displacement(origin, pose):
        reached = displacement(origin, pose)
        yaw = Rotation.from_matrix(origin[:3,:3].T @ pose[:3,:3]).as_euler("xyz")[2]
        distance = np.linalg.norm(reached)
        limits = []
        if distance > MAX_DISPLACEMENT_M:
            limits.append(f"平移超过 {MAX_DISPLACEMENT_M * 1000:g} mm")
        if abs(yaw) > math.radians(MAX_YAW_DEG):
            limits.append(f"偏航超过 {MAX_YAW_DEG:g}°")
        if limits:
            raise ValueError(
                "、".join(limits) +
                f" · 躯干前向 {reached[0]*1000:+.1f} mm，左向 {reached[1]*1000:+.1f} mm，"
                f"合计 {distance*1000:.1f} mm，偏航 {math.degrees(yaw):+.2f}°"
            )
        return reached

    def settle(self, origin, *, require_stand=False):
        anchor = self.pose()
        since = time.monotonic()
        deadline = since + 4.
        while time.monotonic() < deadline:
            self.spin()
            pose = self.pose()
            self.checked_displacement(origin, pose)
            if self.publisher is not None:
                self.drive_state()
                self.velocity()
            elif require_stand and self.drive_state() != (SD, 100):
                anchor, since = pose, time.monotonic()
                continue
            angle = Rotation.from_matrix(anchor[:3,:3].T @ pose[:3,:3]).magnitude()
            if np.linalg.norm(pose[:3,3]-anchor[:3,3]) > .004 or angle > math.radians(.7):
                anchor, since = pose, time.monotonic()
            if time.monotonic()-since >= .5:
                return pose
        if require_stand:
            mode, status = self.feedback.read()[:2]
            raise ValueError(f"未确认恢复稳定站立并停稳 · {mode} {status}")
        raise ValueError("里程计未确认停稳")

    def run(self, req):
        self.frame = req["odom_frame"]
        captured = rigid(req["odom_from_torso"])
        shift = correction(req["target"], req["side"])
        deadline = time.monotonic()+4
        reason = "等待首次采样"
        while time.monotonic() < deadline:
            self.spin()
            try:
                self.feedback.read()
                origin = self.pose()
                break
            except (ValueError, TransformException) as exc:
                reason = str(exc)
        else:
            raise ValueError(f"对位起始位姿未就绪 · {reason}")
        if abs(self.odom[1]-req["stamp_ns"]) > 20_000_000_000 or np.linalg.norm(displacement(captured, origin)) > .012:
            raise ValueError("目标快照过期或机器人已移动，请重新取帧")
        if Rotation.from_matrix(captured[:3,:3].T @ origin[:3,:3]).magnitude() > math.radians(3):
            raise ValueError("拍摄后躯干朝向已改变")
        self.settle(origin)
        if self.node.count_publishers(TOPIC):
            raise ValueError("已有上肢指令发布者")
        mode = self.feedback.read()[:2]
        if mode not in ((SD,100),(URS,100)):
            raise ValueError(f"开始对位需要稳定站立或 URS，当前 {mode}")
        segment_reports = []
        if np.any(shift):
            cloud = np.asarray(req["scene_m"], dtype=float)
            if cloud.ndim != 2 or cloud.shape[1] != 3 or len(cloud)<100 or not np.isfinite(cloud).all():
                raise ValueError("缺少可见桌沿和前方障碍点")
            near = cloud[(cloud[:,0] > .15) & (cloud[:,2] < .25)]
            for s in np.linspace(0, 1, 12):
                if any(np.any((near[:,0] < .22 + max(0, dx)) & (np.abs(near[:,1]-dy) < .19))
                       for dx, dy in ((0, s*shift[1]), (s*shift[0], shift[1]))):
                    raise ValueError("双目可见障碍侵入整机对位空间")
            self.switch(SD)
            # A timed-out remote can remain named until the next source sends motion.
            remote = self.feedback.samples["mc"][1].input_source
            if remote.name == "rc" and remote.timeout > 0:
                wait_until = time.monotonic() + remote.timeout / 1000. + .1
                while time.monotonic() < wait_until:
                    self.spin()
                    self.checked_displacement(origin, self.pose())
                    if self.feedback.samples["mc"][1].input_source.name != "rc":
                        break
                    if self.rc_zero_since is None:
                        break
                    if time.monotonic() - self.rc_zero_since > remote.timeout / 1000.:
                        break
            self.drive_state()
            tracking_error = None
            registered = False
            try:
                # AimDK initiates walking from stable standing on a velocity command.
                self.source(McInputAction.INPUTACTION_ADD)
                registered = True
                publisher = self.node.create_publisher(
                    McLocomotionVelocity, VELOCITY, self.feedback.qos)
                standing = self.settle(origin, require_stand=True)
                initial_feet = self.ankle_positions(standing)
                if publisher.get_subscription_count() <= 1:  # exclude our own RC monitor
                    raise ValueError("速度话题尚无匹配订阅者，未发送起步指令")
                self.publisher = publisher
                for axis in (1, 0):
                    if shift[axis] == 0:
                        continue
                    deadline = time.monotonic() + AXIS_TIMEOUT_S
                    peak_command = 0.
                    sent_count = 0
                    axis_origin = None
                    motion_seen = False
                    arbitration_count = 0
                    start_count = 0
                    first_start = last_start = 0.
                    source_seen_at_start = False
                    entered_walk = False
                    direction = np.sign(shift[axis])
                    while time.monotonic()<deadline:
                        self.spin()
                        pose = self.pose()
                        reached = self.checked_displacement(origin, pose)
                        mode, status = self.drive_state()
                        remaining = (shift[axis] - reached[axis])*direction
                        other = 1-axis
                        expected_other = shift[1] if axis == 0 else 0.
                        deviation = reached[other] - expected_other
                        violations = []
                        if abs(deviation) > MAX_AXIS_DEVIATION_M:
                            violations.append(
                                f"偏离轴线 {abs(deviation)*1000:.1f} mm"
                                f"（限 {MAX_AXIS_DEVIATION_M*1000:g}）"
                            )
                        if remaining < -MAX_AXIS_OVERSHOOT_M:
                            violations.append(
                                f"越过目标 {-remaining*1000:.1f} mm"
                                f"（限 {MAX_AXIS_OVERSHOOT_M*1000:g}）"
                            )
                        if violations:
                            name = ("前后", "左右")[axis]
                            segment = shift.copy()
                            segment[other] = expected_other
                            tracking_error = (
                                f"{name}段" + "、".join(violations) +
                                f" · 本段目标 {offset_mm(segment)} · 触发时 {offset_mm(reached)}"
                            )
                            break
                        if remaining < .008:
                            break
                        if mode == WALK:
                            entered_walk = True
                        if axis_origin is None:
                            axis_origin = reached[axis]
                        progress = (reached[axis] - axis_origin) * direction
                        motion_seen |= abs(progress) >= .008
                        owns_source = self.feedback.samples["mc"][1].input_source.name == SOURCE
                        starting = owns_source and mode == SD and not (entered_walk or motion_seen)
                        if status == 200 or (mode == SD and entered_walk):
                            self.velocity()
                            continue
                        speed = self.axis_speed(
                            axis, direction, remaining, starting=starting,
                            following=owns_source and (entered_walk or motion_seen),
                        )
                        if not owns_source:
                            arbitration_count += 1
                        self.velocity(axis, speed)
                        sent_count += 1
                        if starting:
                            last_start = time.monotonic()
                            if not start_count:
                                first_start = last_start
                            start_count += 1
                            source_seen_at_start |= self.feedback.samples["mc"][1].input_source.name == SOURCE
                        peak_command = max(peak_command, abs(speed))
                    else:
                        name = ("前后", "左右")[axis]
                        mc = self.feedback.samples["mc"][1]
                        tracking_error = (
                            f"{name}对位未跟随 · {AXIS_TIMEOUT_S:g} 秒超时 · 目标 {shift[axis]*1000:+.1f} mm，"
                            f"实测 {reached[axis]*1000:+.1f} mm · 下发峰值 {peak_command:g} m/s · "
                            f"{mode} {status} · 速度源 {mc.input_source.name or '无'} · "
                            f"等待速度源时发出 {arbitration_count} 帧，起步发出 {start_count} 帧，首末间隔 {(last_start-first_start)*1000:.0f} ms，"
                            f"起步期间观察到本速度源 {source_seen_at_start}，观察到行走 {entered_walk}"
                        )
                    if tracking_error:
                        break
                    name = ("前后", "左右")[axis]
                    segment_reports.append(
                        f"{name}段发出 {sent_count} 帧非零指令，峰值 {peak_command:g} m/s，"
                        f"停发时 {offset_mm(reached)}"
                    )
                    self.velocity()
                    settled = self.settle(origin)
                    feet_delta = self.ankle_positions(settled) - initial_feet
                    forward = origin[:2, 0] / np.linalg.norm(origin[:2, 0])
                    left = np.array([-forward[1], forward[0]])
                    foot_offsets = feet_delta[:, :2] @ np.column_stack((forward, left))
                    center = foot_offsets.mean(axis=0)
                    segment_reports.append(
                        f"双踝中点 {offset_mm(center)}，左踝 {offset_mm(foot_offsets[0])}，"
                        f"右踝 {offset_mm(foot_offsets[1])}，"
                        f"{name}轴误差 {(center[axis] - shift[axis])*1000:+.1f} mm"
                    )
                    if center[axis] * direction <= 0 or abs(center[axis] - shift[axis]) > ALIGNMENT_TOLERANCE_M:
                        tracking_error = (
                            f"{name}段双踝未确认到位 · 目标 {shift[axis]*1000:+.1f} mm，"
                            f"容差 {ALIGNMENT_TOLERANCE_M*1000:g} mm · "
                            + " · ".join(segment_reports)
                        )
                        break
            finally:
                try:
                    if self.publisher is not None:
                        for _ in range(5):
                            self.velocity()
                            time.sleep(.02)
                finally:
                    self.publisher = None
                    if registered:
                        self.source(McInputAction.INPUTACTION_DELETE)
            # Stop publishing before waiting for the controller's automatic return to standing.
            try:
                stopped = self.settle(origin, require_stand=True)
            except (ValueError, TransformException) as exc:
                if tracking_error:
                    raise ValueError(f"{tracking_error} · 停稳检查失败 {exc}") from exc
                raise
            if tracking_error:
                raise ValueError(f"{tracking_error} · 停稳后 {offset_mm(displacement(origin, stopped))}")
            measured = displacement(origin, stopped)
            error = measured - shift
            segment_reports.append(f"站立停稳后对位误差 {offset_mm(error)}")
            if np.max(abs(error)) > ALIGNMENT_TOLERANCE_M:
                raise ValueError(
                    f"停稳位置与要求的对位位置不符 · 目标 {offset_mm(shift)} · "
                    f"停稳后 {offset_mm(measured)}（每轴限 {ALIGNMENT_TOLERANCE_M*1000:g} mm） · "
                    + " · ".join(segment_reports)
                )
        self.switch(URS)
        stopped = self.settle(origin)
        if self.feedback.read()[:2] != (URS, 100):
            raise ValueError("停稳后未保持 URS，已中止复拍")
        measured = displacement(origin, stopped)
        error = measured - shift
        segment_reports.append(f"切换 URS 后对位误差 {offset_mm(error)}")
        if np.max(abs(error)) > ALIGNMENT_TOLERANCE_M:
            raise ValueError(
                f"切换 URS 后实测位置偏离要求 · 误差 {offset_mm(error)}"
                f"（每轴限 {ALIGNMENT_TOLERANCE_M*1000:g} mm）"
            )
        return dict(base_measured_m=measured.tolist(), requested_m=shift.tolist(),
                    segment_reports=segment_reports)


if __name__ == "__main__":
    def cancel(*_):
        raise KeyboardInterrupt

    rclpy.init(args=[])
    signal.signal(signal.SIGTERM, cancel)
    node = rclpy.create_node("x2_local_pick_alignment")
    try:
        print(json.dumps(Base(node).run(json.load(sys.stdin))))
    except (ValueError, RuntimeError, TransformException) as exc:
        sys.exit(str(exc))
    finally:
        node.destroy_node()
        rclpy.try_shutdown()

