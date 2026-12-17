#!/usr/bin/env python3
import math
import numpy as np
from array import array

import rclpy
from rclpy.node import Node
from rclpy.qos import (
    qos_profile_sensor_data,
    QoSProfile, ReliabilityPolicy, DurabilityPolicy, HistoryPolicy
)
from sensor_msgs.msg import PointCloud2, PointField


def rpy_to_R(roll, pitch, yaw):
    cr, sr = math.cos(roll), math.sin(roll)
    cp, sp = math.cos(pitch), math.sin(pitch)
    cy, sy = math.cos(yaw), math.sin(yaw)
    Rz = np.array([[cy, -sy, 0],
                   [sy,  cy, 0],
                   [ 0,   0, 1]], dtype=np.float64)
    Ry = np.array([[ cp, 0, sp],
                   [  0, 1,  0],
                   [-sp, 0, cp]], dtype=np.float64)
    Rx = np.array([[1,  0,   0],
                   [0, cr, -sr],
                   [0, sr,  cr]], dtype=np.float64)
    return (Rz @ Ry @ Rx)


def make_pointfield(name, offset, datatype, count=1):
    f = PointField()
    f.name = name
    f.offset = offset
    f.datatype = datatype
    f.count = count
    return f


def rectify_cloud(msg, rotation, timestamp_scale, output_frame):
    """Copy packed records, including unknown fields, then transform the columns in bulk."""
    fields = {field.name: field for field in msg.fields}
    step = msg.point_step
    endian = ">" if msg.is_bigendian else "<"
    if msg.row_step < step * msg.width or len(msg.data) < msg.row_step * msg.height:
        raise ValueError("truncated point cloud or invalid row stride")
    for name in ("x", "y", "z", "timestamp"):
        field = fields.get(name)
        kind = PointField.FLOAT64 if name == "timestamp" else PointField.FLOAT32
        size = 8 if name == "timestamp" else 4
        if (field is None or field.datatype != kind or field.count != 1
                or field.offset + size > step):
            raise ValueError(f"missing or invalid {name} field")

    # Strip per-row padding while keeping every byte inside each point record.
    out_step = step + 4
    data = array("B", [0]) * (msg.width * msg.height * out_step)
    records = np.frombuffer(data, dtype=np.uint8).reshape(msg.height, msg.width, out_step)
    records[:, :, :step] = np.ndarray(
        (msg.height, msg.width, step), dtype=np.uint8, buffer=msg.data,
        strides=(msg.row_step, step, 1))

    def column(offset, dtype):
        return np.ndarray(msg.width * msg.height, dtype=endian + dtype, buffer=data,
                          offset=offset, strides=(out_step,))

    coords = [column(fields[name].offset, "f4") for name in "xyz"]
    rotated = np.column_stack(coords) @ rotation.T
    for dest, values in zip(coords, rotated.T):
        dest[:] = values
    stamps = column(fields["timestamp"].offset, "f8")
    if not np.isfinite(stamps).all():
        raise ValueError("non-finite point timestamp")
    column(step, "f4")[:] = (stamps - stamps.min()) * timestamp_scale

    out = PointCloud2()
    out.header.stamp = msg.header.stamp
    out.header.frame_id = output_frame
    out.height, out.width = msg.height, msg.width
    out.fields = [f for f in msg.fields if f.name != "time"]
    out.fields.append(make_pointfield("time", step, PointField.FLOAT32))
    out.is_bigendian = msg.is_bigendian
    out.point_step = out_step
    out.row_step = out_step * msg.width
    out.is_dense = msg.is_dense
    out.data = data
    return out


class PclRectifier(Node):
    def __init__(self):
        super().__init__("pcl_rectifier")

        # ===== 你只改这里（固定配置，无需终端参数）=====
        self.input_topic  = "/aima/hal/sensor/lidar_chest_front/lidar_pointcloud"
        self.output_topic = "/lidar/points_rectified"
        self.output_frame = self.declare_parameter("output_frame", "lidar_chest_front").value

        # 点云扶正（按你之前选好的）
        self.roll_deg  = -90.0
        self.pitch_deg = 0.0
        self.yaw_deg   = 0.0

        # timestamp 单位：你的 span≈9.48e7 对应 0.0948s → 强烈像 ns
        self.timestamp_scale = 1e-9   # raw timestamp * 1e-9 = seconds
        # =================================================

        self.R = rpy_to_R(math.radians(self.roll_deg),
                          math.radians(self.pitch_deg),
                          math.radians(self.yaw_deg))
                          
        # Mapping can request reliable delivery from compatible X2 publishers.
        reliable = self.declare_parameter("reliable_input", False).value
        qos_in = QoSProfile(depth=5, reliability=ReliabilityPolicy.RELIABLE) if reliable else qos_profile_sensor_data

        # ✅ 输出：给下游用（RELIABLE）
        qos_out = QoSProfile(
            history=HistoryPolicy.KEEP_LAST,
            depth=5,
            reliability=ReliabilityPolicy.RELIABLE,
            durability=DurabilityPolicy.VOLATILE
        )
                         

        self.pub = self.create_publisher(PointCloud2, self.output_topic, qos_out)
        self.sub = self.create_subscription(PointCloud2, self.input_topic, self.cb, qos_in)
        
        self.get_logger().info(f"Rectifier started: {self.input_topic} -> {self.output_topic}")
        self.get_logger().info(f"RPY(deg): {self.roll_deg}, {self.pitch_deg}, {self.yaw_deg}")
        self.get_logger().info(f"timestamp_scale={self.timestamp_scale} (raw->sec), output adds field 'time' (float32, rel)")

    def cb(self, msg: PointCloud2):
        stamp = msg.header.stamp
        if not msg.width or not msg.height or not msg.data or (stamp.sec == 0 and stamp.nanosec == 0):
            self.get_logger().warning(
                f"Discarding invalid lidar frame: stamp={stamp.sec}.{stamp.nanosec:09d}, "
                f"points={msg.width * msg.height}, bytes={len(msg.data)}",
                throttle_duration_sec=1.0,
            )
            return
        try:
            out = rectify_cloud(msg, self.R, self.timestamp_scale, self.output_frame)
        except ValueError as error:
            self.get_logger().warning(f"Discarding invalid lidar frame: {error}",
                                      throttle_duration_sec=1.0)
            return
        self.pub.publish(out)


def main():
    rclpy.init()
    node = PclRectifier()
    try:
        rclpy.spin(node)
    except (KeyboardInterrupt, rclpy.executors.ExternalShutdownException):
        pass
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == "__main__":
    main()
