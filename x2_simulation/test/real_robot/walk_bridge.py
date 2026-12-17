"""Opt-in, attended X2 path following. Never switch motion modes."""
import math
import os
import select
import sys
import termios
import tty
from time import monotonic, sleep
from uuid import uuid4

import rclpy
from aimdk_msgs.msg import McInputAction, McLocomotionVelocity
from aimdk_msgs.srv import GetMcAction, SetMcInputSource

TOPIC = "/aima/mc/locomotion/velocity"
ZERO = (0., 0., 0.)


def limited(msg):
    x, y, w = msg.linear.x, msg.linear.y, msg.angular.z
    if not all(math.isfinite(v) for v in (x, y, w)) or x < 0 or abs(y) > 1e-5:
        raise ValueError("无效、倒退或横移指令")
    scale = max(1., x / .15, abs(w) / .18)
    return x / scale, 0., w / scale


class WalkBridge:
    def __init__(self, node, cmd):
        self.node, self.cmd = node, cmd
        self.source = "node.x2nav_" + uuid4().hex[:8]
        self.pub = node.create_publisher(McLocomotionVelocity, TOPIC, 1)
        self.client = node.create_client(SetMcInputSource, "/aimdk_5Fmsgs/srv/SetMcInputSource")
        self.mode = node.create_client(GetMcAction, "/aimdk_5Fmsgs/srv/GetMcAction")
        self.registered = False
        self.terminal = None
        self.reset()

    def reset(self):
        self.last_cmd = self.last_key = self.last_tick = 0.
        self.command = ZERO
        self.moving = False
        self.error = None

    def call(self, client, req):
        if not client.wait_for_service(timeout_sec=3):
            raise RuntimeError("AimDK 服务不可用")
        req.request.header.stamp = self.node.get_clock().now().to_msg()
        future = client.call_async(req)
        rclpy.spin_until_future_complete(self.node, future, timeout_sec=2)
        if not future.done() or future.result() is None:
            raise RuntimeError("AimDK 服务超时")
        return future.result()

    def source_action(self, action):
        req = SetMcInputSource.Request()
        req.action.value = action
        req.input_source.name = self.source
        req.input_source.priority = 30
        req.input_source.timeout = 300
        if self.call(self.client, req).response.header.code != 0:
            raise RuntimeError(f"AimDK 控制源操作失败 {self.source} {action}")

    def open(self):
        resp = self.call(self.mode, GetMcAction.Request())
        if resp.header.code or resp.info.status.value != 100 or resp.info.action_desc != "STAND_DEFAULT":
            raise RuntimeError(f"请先确认稳定站立，当前 {resp.info.action_desc} {resp.info.status.value}")
        if not self.pub.get_subscription_count():
            raise RuntimeError("未发现 AimDK 行走订阅端")
        self.terminal = termios.tcgetattr(sys.stdin)
        tty.setcbreak(sys.stdin.fileno())
        self.source_action(McInputAction.INPUTACTION_ADD)
        self.registered = True
        print(f"已注册 {self.source}。路径出现后在本终端持续按 W，空格取消，Ctrl+C 退出。", flush=True)

    def publish(self, values):
        msg = McLocomotionVelocity()
        msg.source = self.source
        msg.header.stamp = self.node.get_clock().now().to_msg()
        msg.forward_velocity, msg.lateral_velocity, msg.angular_velocity = values
        self.pub.publish(msg)

    def stop(self):
        if self.registered:
            self.publish(ZERO)
        self.reset()

    def receive(self, msg):
        try:
            self.command = limited(msg)
            self.last_cmd = monotonic()
        except ValueError as exc:
            self.error = str(exc)

    def tick(self, enabled):
        now = monotonic()
        keys = b""
        if select.select([sys.stdin], [], [], 0)[0]:
            keys = os.read(sys.stdin.fileno(), 128).lower()
            if not keys or b" " in keys:
                self.stop()
                return "操作员取消"
        if not enabled:
            if self.moving:
                self.stop()
            else:
                self.reset()
            return None
        if self.error:
            return self.error
        if self.moving and (now - self.last_tick > .2 or now - self.last_cmd > .25
                            or now - self.last_key > .25):
            return "按键、速度或程序更新中断"
        if b'w' in keys and now - self.last_cmd < .25:
            # Require auto-repeat, never start on a single key press.
            if now - self.last_key < .25 and not self.moving:
                self.moving = True
                print("【行走许可】持续按住 W，空格取消。", flush=True)
            self.last_key = now
        if self.moving and now - self.last_tick >= .02:
            pubs = self.node.get_publishers_info_by_topic(self.cmd)
            if len(pubs) != 1 or pubs[0].node_name != "controller_server":
                return "速度发布者异常"
            if not self.pub.get_subscription_count():
                return "AimDK 接收端丢失"
            self.publish(self.command)
            self.last_tick = now
        return None

    def close(self):
        try:
            if self.registered:
                for _ in range(5):
                    self.publish(ZERO)
                    sleep(.02)
                self.source_action(McInputAction.INPUTACTION_DELETE)
        finally:
            if self.terminal is not None:
                termios.tcsetattr(sys.stdin, termios.TCSANOW, self.terminal)
