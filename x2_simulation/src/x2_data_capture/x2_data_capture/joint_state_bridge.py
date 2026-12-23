"""Publish an RViz-ready joint state and joint-health marker from X2 feedback."""

import cmath
import math
import time

import rclpy
from aimdk_msgs.msg import HandStateArray, JointStateArray
from rclpy.node import Node
from rclpy.qos import (
    DurabilityPolicy,
    QoSProfile,
    ReliabilityPolicy,
    qos_profile_sensor_data,
)
from sensor_msgs.msg import JointState
from std_msgs.msg import String
from visualization_msgs.msg import Marker


STATE_TOPICS = {
    "head": "/aima/hal/joint/head/state",
    "waist": "/aima/hal/joint/waist/state",
    "arm": "/aima/hal/joint/arm/state",
    "leg": "/aima/hal/joint/leg/state",
}


def finger_angles(opening):
    """Close the planar X2 v1.4 linkage while keeping the two pads parallel."""
    # URDF pivot coordinates in mm, in the narrow finger's local XY plane.
    crank = complex(30.852, 18.551)
    coupler = complex(18.118, -15.740)
    pad_pin = complex(0, -10.4)
    loop_base = complex(17.370, 2.133)
    loop = crank + coupler + pad_pin - loop_base

    # The distal joint lies on both the coupler and return-link circles.
    pivot = crank * cmath.rect(1, opening)
    baseline = loop_base - pad_pin - pivot
    cosine = (abs(baseline)**2 + abs(coupler)**2 - abs(loop)**2) / (
        2 * abs(baseline) * abs(coupler)
    )
    direction = cmath.phase(baseline) + math.acos(max(-1.0, min(1.0, cosine)))
    distal = pivot + cmath.rect(abs(coupler), direction)
    rotation = direction - cmath.phase(coupler)
    loop_rotation = cmath.phase((distal + pad_pin - loop_base) / loop)
    # Revolute axes point along -Z. The wide finger mirrors these angles.
    return opening - rotation, rotation, -loop_rotation


class JointStateBridge(Node):
    def __init__(self):
        super().__init__("x2_data_capture_joint_state_bridge")
        self.declare_parameter("robot_description", "")
        self.received = {}
        self.positions = {}
        self.velocities = {}
        self.efforts = {}
        self.faults = {}

        for group, topic in STATE_TOPICS.items():
            self.create_subscription(
                JointStateArray,
                topic,
                lambda message, group=group: self.receive_joints(group, message),
                qos_profile_sensor_data,
            )

        self.create_subscription(
            HandStateArray,
            "/aima/hal/joint/hand/state",
            self.receive_hands,
            qos_profile_sensor_data,
        )

        self.joint_publisher = self.create_publisher(JointState, "/joint_states", 10)
        self.model_publisher = self.create_publisher(
            JointState, "/x2_data_capture/model_joint_states", 10
        )
        description = self.get_parameter("robot_description").value
        if description:
            description_qos = QoSProfile(
                depth=1,
                durability=DurabilityPolicy.TRANSIENT_LOCAL,
                reliability=ReliabilityPolicy.RELIABLE,
            )
            self.description_publisher = self.create_publisher(
                String, "/robot_description", description_qos
            )
            message = String()
            message.data = description
            self.description_publisher.publish(message)
        self.marker_publisher = self.create_publisher(
            Marker, "/x2_data_capture/health_marker", 10
        )
        self.create_timer(0.1, self.publish_state)

    def receive_joints(self, group, message):
        received_at = time.monotonic()
        self.received[group] = received_at
        self.faults[group] = bool(message.state.value) or any(
            joint.error_code for joint in message.joints
        )
        for joint in message.joints:
            self.positions[joint.name] = joint.position
            self.velocities[joint.name] = joint.velocity
            self.efforts[joint.name] = joint.effort

    def receive_hands(self, message):
        received_at = time.monotonic()
        self.received["hand"] = received_at
        self.faults["hand"] = (
            message.left_hand_type.value != 2
            or message.right_hand_type.value != 2
            or not message.left_hands
            or not message.right_hands
            or any(hand.faultcode for hand in message.left_hands)
            or any(hand.faultcode for hand in message.right_hands)
        )
        for side, hand_states in (
            ("L", message.left_hands),
            ("R", message.right_hands),
        ):
            if not hand_states:
                continue
            hand = hand_states[0]
            opening = max(0.0, min(1.0, hand.position))
            self.positions[f"{side}_claw_joint"] = -opening
            self.velocities[f"{side}_claw_joint"] = -hand.velocity
            self.efforts[f"{side}_claw_joint"] = hand.effort

    def publish_state(self):
        if self.positions:
            now = self.get_clock().now().to_msg()
            state = JointState()
            state.header.stamp = now
            state.name = list(self.positions)
            state.position = [self.positions[name] for name in state.name]
            state.velocity = [self.velocities.get(name, 0.0) for name in state.name]
            state.effort = [self.efforts.get(name, 0.0) for name in state.name]
            self.joint_publisher.publish(state)

            model = JointState(header=state.header, name=list(state.name), position=list(state.position))
            for side in ("L", "R"):
                claw = self.positions.get(f"{side}_claw_joint")
                if claw is None:
                    continue
                angles = finger_angles(-claw)
                for finger, sign in (("narrow", 1), ("wide", -1)):
                    for suffix, angle in zip(("2", "3", "_loop"), angles):
                        model.name.append(f"{side}_hand_{finger}{suffix}_joint")
                        model.position.append(sign * angle)
            self.model_publisher.publish(model)

        now = time.monotonic()
        groups = ["head", "waist", "arm", "leg", "hand"]
        states = {
            group: now - self.received[group]
            for group in groups
            if group in self.received
        }
        marker = Marker()
        marker.header.frame_id = "x2_view/pelvis"
        marker.header.stamp = self.get_clock().now().to_msg()
        marker.ns = "capture_health"
        marker.id = 0
        marker.type = Marker.TEXT_VIEW_FACING
        marker.action = Marker.ADD
        marker.pose.position.z = 0.93
        marker.pose.orientation.w = 1.0
        marker.scale.z = 0.035
        marker.color.a = 1.0

        stale_after = 0.5
        joint_lines = []
        stale = False
        for group in groups:
            age = states.get(group)
            if age is None:
                joint_lines.append(f"{group} WAIT")
                stale = True
            else:
                suffix = " FAULT" if self.faults.get(group, False) else ""
                joint_lines.append(f"{group} {age:.2f}s{suffix}")
                stale |= age > stale_after
                stale |= self.faults.get(group, False)
        marker.text = "\n".join(joint_lines)
        if stale:
            marker.color.r = 1.0
            marker.color.g = 0.55
            marker.color.b = 0.1
        else:
            marker.color.r = 0.15
            marker.color.g = 1.0
            marker.color.b = 0.35
        marker.lifetime.sec = 0
        marker.lifetime.nanosec = 400_000_000
        self.marker_publisher.publish(marker)


def main(args=None):
    rclpy.init(args=args)
    node = JointStateBridge()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.try_shutdown()
