"""Lockstep AIMDK ROS 2 loopback for the offline retail fixture."""

import time
from uuid import uuid4

import mujoco as mj
import numpy as np
import rclpy
from rclpy.executors import SingleThreadedExecutor
from aimdk_msgs.msg import (
    HandState, HandStateArray, JointCommand, JointCommandArray, JointState,
    JointStateArray, McCommonState, UpperBodyCommandArray,
)

from .table_pose import Feedback, Geometry, JOINTS, SIDES, SLICES, TOPIC, URS, command, stream_start


class RetailLoop:
    def __init__(self, model, data):
        self.model, self.data = model, data
        self.geometry = Geometry()
        self.indices = [model.joint(n).qposadr.item() for n in JOINTS]
        self.head_target = data.qpos[self.indices[:2]].copy()
        self.bias = np.zeros(7)
        self.drive = data.qpos[self.indices[2:]].copy()
        self.sequence = 0
        self.received = None
        self.states = {
            "/aima/hal/joint/head/state": JointStateArray(),
            "/aima/hal/joint/arm/state": JointStateArray(),
            "/aima/hal/joint/hand/state": HandStateArray(),
            "/aima/mc/common/state": McCommonState(),
            "/aima/hal/joint/arm/command": JointCommandArray(),
        }
        prefix = "/retail_" + uuid4().hex
        args = ["--ros-args"]
        for topic in [TOPIC, *self.states]:
            args.extend(["-r", topic + ":=" + prefix + topic])
        rclpy.init(args=[])
        try:
            self.node = rclpy.create_node("retail_loop", cli_args=args, use_global_arguments=False)
            self.executor = SingleThreadedExecutor()
            self.executor.add_node(self.node)
            self.fb = Feedback(self.node)
            self.pub = self.node.create_publisher(UpperBodyCommandArray, TOPIC, self.fb.qos)
            self.node.create_subscription(UpperBodyCommandArray, TOPIC, self.receive, self.fb.qos)
            self.publishers = {k: self.node.create_publisher(type(v), k, self.fb.qos)
                               for k, v in self.states.items()}
            self.wait(lambda: all(p.get_subscription_count() for p in
                                  [self.pub, *self.publishers.values()]), "发现订阅者", 3.)
            print("AIMDK loopback", self.pub.topic_name, flush=True)
        except BaseException:
            self.close()
            raise

    def close(self):
        if hasattr(self, "executor"):
            self.executor.shutdown()
        if hasattr(self, "node"):
            self.node.destroy_node()
        rclpy.try_shutdown()
        print("AIMDK simulation released", self.sequence, flush=True)

    def wait(self, ready, label, timeout=.12):
        deadline = time.monotonic() + timeout
        while not ready():
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise RuntimeError("AIMDK 超时 " + label)
            self.executor.spin_once(timeout_sec=min(.01, remaining))

    def receive(self, msg):
        if msg.header.sequence != self.sequence or msg.hand_sub_mode != msg.HAND_CLAW_OPEN_CLOSE:
            raise RuntimeError("AIMDK 指令序号或夹爪模式异常")
        self.received = msg

    def sample(self):
        head, arm, hands, mc, drive = self.states.values()
        angles = self.data.qpos[self.indices]
        head.joints = [JointState(name=n, position=float(v)) for n, v in zip(JOINTS[:2], angles[:2])]
        arm.joints = [JointState(name=n, position=float(v)) for n, v in zip(JOINTS[2:], angles[2:])]
        drive.joints = [JointCommand(name=n, position=float(v)) for n, v in zip(JOINTS[2:], self.drive)]
        arm.header.stamp = self.node.get_clock().now().to_msg()
        for side, letter in zip(SIDES, "LR"):
            angle = self.data.joint(letter + "_claw_joint").qpos[0]
            getattr(hands, side + "_hand_type").value = 2
            setattr(hands, side + "_hands", [HandState(position=float(np.clip(-angle / .8, 0, 1)))])
        mc.action_info.action_desc = URS
        mc.action_info.status.value = 100
        self.fb.samples.clear()
        for topic, msg in self.states.items():
            self.publishers[topic].publish(msg)
        self.wait(lambda: len(self.fb.samples) == 5, "HAL 反馈")
        mode, status, measured, grip = self.fb.read()
        if (mode, status) != (URS, 100):
            raise RuntimeError("URS 未就绪")
        return measured, grip

    def move(self, target, opening=None, velocity=None):
        measured, grip = self.sample()
        desired = stream_start(measured, self.fb.drive(), self.geometry)
        if len(target) == 2:
            desired[:2] = target
        else:
            desired[:2] = self.head_target
            desired[SLICES[1]] = target + self.bias
        if opening is not None:
            grip[1] = float(opening)
        low, high = self.geometry.limits.T
        if not np.all((desired >= low) & (desired <= high)):
            raise RuntimeError(f"AIMDK 超出 URDF 限位 {desired}")
        self.sequence += 1
        self.received = None
        stamp = self.fb.samples["arm"][1].header.stamp
        self.pub.publish(command(desired, grip, URS, self.sequence, stamp))
        self.wait(lambda: self.received is not None, "上身指令")
        self.apply(self.received, velocity)

    def start_segment(self):
        measured, _ = self.sample()
        self.bias = (self.fb.drive() - measured[2:])[7:]
        return measured[SLICES[1]]

    def apply(self, msg, velocity):
        # The simulated position servo holds the base and drives the arm.
        # During contact only the fingers and the product evolve freely.
        data, model = self.data, self.model
        self.drive = np.array(msg.arm_pos)
        self.head_target = np.array(msg.head_pos)
        if velocity is not None:
            stop = model.joint("R_claw_joint").qposadr.item()
            data.qpos[:stop] = self.fixed[:stop]
        data.qpos[self.indices] = np.r_[msg.head_pos, self.drive]
        opening = .8 * msg.hand_pos[1]
        if velocity is None:
            data.joint("R_claw_joint").qpos[0] = -opening
            data.joint("R_hand_wide1_joint").qpos[0] = opening
            mj.mj_forward(model, data)
            self.fixed = data.qpos.copy()
            return
        arm = model.joint("right_shoulder_pitch_joint").id + np.arange(7)
        data.qvel[:model.jnt_dofadr[arm[0]]] = 0
        data.qvel[model.jnt_dofadr[arm]] = velocity
        data.actuator("motor_R_claw_joint").ctrl[0] = -opening
        mj.mj_step(model, data)
