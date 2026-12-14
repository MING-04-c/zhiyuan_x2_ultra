"""Read the X2 mounts and mirror the simulator's current joint positions."""

from pathlib import Path
from xml.etree import ElementTree

import mujoco
import numpy as np
from aimdk_msgs.msg import JointStateArray
from geometry_msgs.msg import Quaternion
from nav_msgs.msg import Odometry
from rclpy.qos import qos_profile_sensor_data


ROBOT_DIR = Path('/workspace/sim_mujoco/configuration/robot/x2_urdf_v1.4')
NANOSECONDS = 1_000_000_000
MAX_JOINT_AGE = 50_000_000


def stamp_ns(stamp):
    return stamp.sec * NANOSECONDS + stamp.nanosec


def sensor_stamp(node, stamp, previous):
    received = node.get_clock().now().nanoseconds
    value = stamp_ns(stamp)
    # The simulator occasionally rounds seconds up at a second rollover.
    if stamp.nanosec >= NANOSECONDS - 2_000_000 and abs(value - received - NANOSECONDS) < 100_000_000:
        value -= NANOSECONDS
        node.get_logger().warning('Corrected a MuJoCo sensor timestamp at second rollover',
                                  throttle_duration_sec=5.0)
    if previous < value <= received + NANOSECONDS // 2:
        return value
    return None


def quaternion(matrix):
    result = np.empty(4)
    mujoco.mju_mat2Quat(result, np.ascontiguousarray(matrix).reshape(9))
    return result


def quat_msg(matrix):
    w, x, y, z = map(float, quaternion(matrix))
    return Quaternion(x=x, y=y, z=z, w=w)


def mount(urdf, joint_name):
    joint = urdf.find(f"joint[@name='{joint_name}']")
    xyz = np.fromstring(joint.find('origin').get('xyz'), sep=' ')
    rpy = np.fromstring(joint.find('origin').get('rpy'), sep=' ')
    q = np.empty(4)
    rotation = np.empty((3, 3))
    mujoco.mju_euler2Quat(q, rpy, 'XYZ')  # Extrinsic URDF roll, pitch, yaw.
    mujoco.mju_quat2Mat(rotation.reshape(9), q)
    return joint.find('parent').get('link'), xyz, rotation


def robot_description(node):
    path = node.declare_parameter('robot_description_file', str(ROBOT_DIR / 'X2-Ultra_omnipicker.urdf')).value
    return ElementTree.parse(path).getroot()


class RobotPose:
    def __init__(self, node, model, required_groups, optional_groups=(), on_odom=None):
        self.node = node
        self.model = model
        self.data = mujoco.MjData(model)
        self.base_qpos = model.joint('floating_base_joint').qposadr[0]
        self.joint_qpos = {
            model.joint(i).name: model.jnt_qposadr[i] for i in range(model.njnt)
            if model.jnt_type[i] == mujoco.mjtJoint.mjJNT_HINGE
        }
        self.required_groups = required_groups
        self.groups = {}
        self.odom = None
        self.last_odom = 0
        self.on_odom = on_odom
        node.create_subscription(Odometry, '/aima/hal/odom/state', self.receive_odom, qos_profile_sensor_data)
        for group in (*required_groups, *optional_groups):
            node.create_subscription(JointStateArray, f'/aima/hal/joint/{group}/state',
                                     lambda msg, group=group: self.receive_joints(group, msg),
                                     qos_profile_sensor_data)
        mujoco.mj_kinematics(model, self.data)

    def receive_joints(self, group, msg):
        stamp = sensor_stamp(self.node, msg.header.stamp, self.groups.get(group, (0,))[0])
        samples = [(self.joint_qpos[j.name], j.position, j.velocity) for j in msg.joints
                   if j.name in self.joint_qpos and np.isfinite(j.position) and np.isfinite(j.velocity)]
        required_count = {'waist': 3, 'head': 2}.get(group, 1)
        if stamp is not None and len(samples) >= required_count:
            self.groups[group] = stamp, samples

    def receive_odom(self, msg):
        pose = msg.pose.pose
        p = np.array([pose.position.x, pose.position.y, pose.position.z])
        q = np.array([pose.orientation.w, pose.orientation.x, pose.orientation.y, pose.orientation.z])
        norm = np.linalg.norm(q)
        stamp = sensor_stamp(self.node, msg.header.stamp, self.last_odom)
        if stamp is None or not np.isfinite(p).all() or not np.isfinite(norm) or norm < 1e-6:
            return
        self.last_odom = stamp
        self.odom = p, q / norm
        if self.on_odom is not None:
            self.on_odom(msg, stamp)

    def update(self):
        stamp = self.last_odom
        if (self.odom is None or self.node.get_clock().now().nanoseconds - stamp > 200_000_000
                or any(abs(stamp - self.groups.get(group, (0,))[0]) > MAX_JOINT_AGE
                       for group in self.required_groups)):
            return None
        p, q = self.odom
        self.data.qpos[self.base_qpos:self.base_qpos + 3] = p
        self.data.qpos[self.base_qpos + 3:self.base_qpos + 7] = q
        for joint_stamp, samples in self.groups.values():
            age = stamp - joint_stamp
            dt = age / NANOSECONDS if abs(age) <= MAX_JOINT_AGE else 0.0
            for qpos, position, velocity in samples:
                self.data.qpos[qpos] = position + dt * velocity
        mujoco.mj_kinematics(self.model, self.data)
        return stamp
