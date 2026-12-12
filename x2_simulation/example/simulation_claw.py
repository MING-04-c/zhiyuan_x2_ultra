"""OmniPicker simulation demo adapted from py_examples/py_examples/hand_control.py."""

from time import monotonic, sleep

import rclpy
from aimdk_msgs.msg import HandCommand, HandCommandArray, HandStateArray, HandType
from rclpy.executors import ExternalShutdownException
from rclpy.node import Node
from rclpy.qos import qos_profile_sensor_data


class ClawDemo(Node):
    def __init__(self):
        super().__init__('simulation_claw_demo')
        self.publisher = self.create_publisher(HandCommandArray, '/x2_sim/claw/command', 10)
        self.positions = None
        self.create_subscription(
            HandStateArray, '/x2_sim/claw/state', self.read_positions, qos_profile_sensor_data
        )

    def read_positions(self, message):
        if message.left_hands and message.right_hands:
            self.positions = (message.left_hands[0].position, message.right_hands[0].position)

    def wait_for_simulation(self):
        deadline = monotonic() + 5.0
        while monotonic() < deadline:
            if self.publisher.get_subscription_count() and self.positions is not None:
                return
            rclpy.spin_once(self, timeout_sec=0.1)
        raise RuntimeError('没有收到夹爪状态，请确认 MuJoCo 已运行默认的 x2_urdf_v1.4 型号。')

    def move_both(self, angle):
        message = HandCommandArray()
        message.left_hand_type.value = HandType.CLAW
        message.right_hand_type.value = HandType.CLAW
        message.left_hands = [HandCommand(name='left_claw_joint', position=angle)]
        message.right_hands = [HandCommand(name='right_claw_joint', position=angle)]

        self.positions = None
        deadline = monotonic() + 4.0
        while monotonic() < deadline:
            message.header.stamp = self.get_clock().now().to_msg()
            self.publisher.publish(message)
            rclpy.spin_once(self, timeout_sec=0.05)
            if self.positions is not None and all(abs(value - angle) <= 0.10 for value in self.positions):
                left, right = self.positions
                self.get_logger().info(f'目标 {angle:.2f} rad，左爪 {left:.2f} rad，右爪 {right:.2f} rad')
                return
        raise RuntimeError(f'夹爪没有到达 {angle:.2f} rad，最后读到的角度为 {self.positions}。')


def main():
    rclpy.init()
    node = ClawDemo()
    try:
        node.wait_for_simulation()
        for angle in (0.0, -0.65, 0.0):
            node.move_both(angle)
            sleep(1.0)
    except (KeyboardInterrupt, ExternalShutdownException):
        return 130
    except RuntimeError as error:
        node.get_logger().error(str(error))
        return 1
    finally:
        node.destroy_node()
        rclpy.try_shutdown()
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
