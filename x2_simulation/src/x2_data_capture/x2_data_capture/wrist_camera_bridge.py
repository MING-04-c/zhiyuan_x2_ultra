"""Forward both PC2 D405 RGB-D streams into the X2 ROS 2 graph for review and recording."""

import argparse
import base64
import json
import os
from pathlib import Path
import shlex
import subprocess
import time

import cv2
import numpy as np
import rclpy
from rclpy.node import Node
from sensor_msgs.msg import CompressedImage, Image
from std_msgs.msg import String


CAMERAS = {
    "243223071283": "left",
    "313123070344": "right",
}


class WristCameraBridge(Node):
    def __init__(self, host, worker_path):
        super().__init__("x2_data_capture_wrist_camera_bridge")
        self.host = host
        self.worker_path = Path(worker_path)
        self.color_publishers = {}
        self.depth_publishers = {}
        self.last_frames = {}
        self.last_errors = {}
        self.last_status_at = 0.0
        self.status_publisher = self.create_publisher(
            String, "/x2_data_capture/wrist_status", 10
        )
        for side in ("left", "right"):
            prefix = f"/aima/hal/sensor/rgbd_wrist_{side}"
            self.color_publishers[side] = self.create_publisher(
                CompressedImage, f"{prefix}/rgb_image/compressed", 10
            )
            self.depth_publishers[side] = self.create_publisher(
                Image, f"{prefix}/depth_image", 10
            )

    def ssh_command(self):
        remote = shlex.join(
            [
                "python3",
                "-u",
                "-",
                "--preview",
                *CAMERAS.keys(),
            ]
        )
        options = []
        known_hosts = Path("/workspace/.cache/pc2_known_hosts")
        if self.host == "agi@10.0.1.41" and known_hosts.is_file():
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
        return [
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
            self.host,
            remote,
        ]

    def publish_frame(self, frame):
        serial = frame.get("serial")
        side = CAMERAS.get(serial)
        kind = frame.get("kind")
        if side is None:
            raise ValueError(f"unexpected D405 serial {serial!r}")
        if "error" in frame:
            key = f"{side}_rgb" if kind == "color" else f"{side}_{kind}"
            error = str(frame["error"])
            if self.last_errors.get(key) != error:
                self.get_logger().warning(f"D405 {key} capture failed: {error}")
            self.last_errors[key] = error
            self.publish_status()
            return

        key = f"{side}_rgb" if kind == "color" else f"{side}_{kind}"
        self.last_errors.pop(key, None)

        stamp = self.get_clock().now().to_msg()
        if kind == "color" and "jpeg" in frame:
            message = CompressedImage()
            message.header.stamp = stamp
            message.header.frame_id = f"rgbd_wrist_{side}_color_optical_frame"
            message.format = "jpeg"
            message.data = base64.b64decode(frame["jpeg"], validate=True)
            self.color_publishers[side].publish(message)
            self.last_frames[f"{side}_rgb"] = time.monotonic()
        elif kind == "depth" and "png" in frame:
            encoded = np.frombuffer(
                base64.b64decode(frame["png"], validate=True), dtype=np.uint8
            )
            depth = cv2.imdecode(encoded, cv2.IMREAD_UNCHANGED)
            if depth is None or depth.dtype != np.uint16 or depth.ndim != 2:
                raise ValueError(f"invalid 16-bit depth frame from {side} D405")
            message = Image()
            message.header.stamp = stamp
            message.header.frame_id = f"rgbd_wrist_{side}_depth_optical_frame"
            message.height, message.width = depth.shape
            message.encoding = "16UC1"
            message.is_bigendian = 0
            message.step = message.width * 2
            message.data = depth.tobytes(order="C")
            self.depth_publishers[side].publish(message)
            self.last_frames[f"{side}_depth"] = time.monotonic()
        else:
            raise ValueError(f"unexpected D405 frame type {kind!r}")
        self.publish_status()

    def publish_status(self):
        now = time.monotonic()
        if now - self.last_status_at < 0.5:
            return
        self.last_status_at = now
        lines = []
        for key in ("left_rgb", "left_depth", "right_rgb", "right_depth"):
            age = now - self.last_frames[key] if key in self.last_frames else None
            if key in self.last_errors:
                value = f"error: {self.last_errors[key]}"
            else:
                value = "waiting" if age is None else f"{age:.2f}s"
            lines.append(f"{key}={value}")
        message = String()
        message.data = " ".join(lines)
        self.status_publisher.publish(message)

    def stream_once(self):
        if not self.worker_path.is_file():
            raise FileNotFoundError(f"PC2 capture worker not found: {self.worker_path}")
        env = os.environ.copy()
        askpass = Path("/workspace/src/x2_pick_place/tools/pc2_askpass.py")
        if askpass.is_file():
            env["SSH_ASKPASS"] = str(askpass)
            env["SSH_ASKPASS_REQUIRE"] = "force"
            env["X2_PREVIEW_PID"] = str(os.getpid())
            tk_lib = Path("/workspace/.cache/preview-tk/usr/lib")
            if tk_lib.is_dir():
                python_paths = [
                    tk_lib / "python3.10",
                    tk_lib / "python3.10/lib-dynload",
                    Path("/workspace/.cache/preview-py310"),
                ]
                env["PYTHONPATH"] = os.pathsep.join(
                    [str(path) for path in python_paths] + [env.get("PYTHONPATH", "")]
                )
                env["LD_LIBRARY_PATH"] = os.pathsep.join(
                    [str(tk_lib), env.get("LD_LIBRARY_PATH", "")]
                )
        process = subprocess.Popen(
            self.ssh_command(),
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=None,
            env=env,
            start_new_session=True,
        )
        try:
            process.stdin.write(self.worker_path.read_bytes())
            process.stdin.close()
            for line in process.stdout:
                if not rclpy.ok():
                    break
                try:
                    frames = json.loads(line)
                    for frame in frames:
                        self.publish_frame(frame)
                except (ValueError, KeyError, TypeError, cv2.error) as exc:
                    self.get_logger().warning(f"D405 frame skipped: {exc}")
            if process.poll() is None:
                process.terminate()
            return process.wait(timeout=2)
        finally:
            if process.stdin is not None and not process.stdin.closed:
                process.stdin.close()
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=2)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()

    def run(self):
        while rclpy.ok():
            try:
                result = self.stream_once()
                if not rclpy.ok():
                    break
                self.last_errors = {
                    f"{side}_{kind}": f"PC2 SSH 取流中断（退出码 {result}）"
                    for side in CAMERAS.values() for kind in ("rgb", "depth")
                }
                self.publish_status()
                if result == 0:
                    self.get_logger().warning("PC2 RGB-D stream ended, reconnecting")
            except (
                OSError,
                RuntimeError,
                ValueError,
                subprocess.SubprocessError,
            ) as exc:
                self.get_logger().error(f"PC2 camera stream unavailable: {exc}")
            if rclpy.ok():
                time.sleep(2)


def main(args=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", default="agi@10.0.1.41")
    parser.add_argument(
        "--worker",
        default="/workspace/src/x2_wrist_cameras/x2_wrist_cameras/pc2_capture.py",
    )
    parsed, _unknown = parser.parse_known_args(args)
    rclpy.init(args=[])
    node = WristCameraBridge(parsed.host, parsed.worker)
    try:
        node.run()
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.try_shutdown()
