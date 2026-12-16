"""Replay only corrected sensor messages in an isolated ROS domain, never recorded TF or odometry."""
import argparse
import os
from pathlib import Path
import signal
import subprocess
import time


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("bag", type=Path)
    args = parser.parse_args()
    os.environ.update(ROS_LOCALHOST_ONLY="1", ROS_DOMAIN_ID="91", RMW_IMPLEMENTATION="rmw_fastrtps_cpp")
    import rclpy
    from nav_msgs.msg import Odometry
    from tf2_msgs.msg import TFMessage
    from ament_index_python.packages import get_package_prefix

    rclpy.init(args=[])
    node = rclpy.create_node("lio_replay_test")
    samples = {name: [] for name in ("odometry", "odometry_predicted", "tf")}

    def observe(name, msg):
        stamp = msg.header.stamp
        samples[name].append(stamp.sec * 10**9 + stamp.nanosec)

    def transforms(msg):
        for tf in msg.transforms:
            if tf.header.frame_id == "test_map" and tf.child_frame_id == "lidar_chest_front":
                observe("tf", tf)

    for topic in ("odometry", "odometry_predicted"):
        node.create_subscription(Odometry, "/replay/" + topic, lambda msg, t=topic: observe(t, msg), 500)
    node.create_subscription(TFMessage, "/tf", transforms, 500)
    root = Path(__file__).resolve().parents[2] / "agibot_ws"
    config = root / "src/spark-fast-lio/spark_fast_lio/config/robosense-e1r.yaml"
    exe = Path(get_package_prefix("spark_fast_lio")) / "lib/spark_fast_lio/spark_lio_mapping"
    topics = ["/x2_real/lidar_rectified", "/x2_real/imu_rectified"]
    cmd = [str(exe), "--ros-args", "--params-file", str(config), "-r", "__ns:=/replay",
           "-r", "lidar:="+topics[0], "-r", "imu:="+topics[1]]
    for param in ("common.map_frame:=test_map", "common.lidar_frame:=lidar_chest_front",
                  "common.imu_frame:=lidar_imu_chest_front", "common.base_frame:=lidar_chest_front",
                  "common.visualization_frame:=base", "gravity_alignment.enable_gravity_alignment:=false",
                  "preprocess.timestamp_unit:=0", "pcd_save.pcd_save_en:=false"):
        cmd += ["-p", param]
    mapper = subprocess.Popen(cmd)
    player = None
    try:
        deadline = time.monotonic() + 100
        player = subprocess.Popen(["ros2", "bag", "play", str(args.bag), "--delay", "2",
                                   "--topics", *topics], stdin=subprocess.DEVNULL)
        while player.poll() is None:
            if mapper.poll() is not None or time.monotonic() > deadline:
                raise RuntimeError("mapper exited or replay timed out")
            rclpy.spin_once(node, timeout_sec=0.1)
        assert player.returncode == 0
        end = time.monotonic()+2
        while time.monotonic() < end:
            rclpy.spin_once(node, timeout_sec=0.1)
        for name, stamps in samples.items():
            bad = sum(b <= a for a,b in zip(stamps, stamps[1:]))
            print(name, len(stamps), "non-increasing", bad)
            assert len(stamps) >= 5 and stamps[0] > 0 and not bad
        assert samples["tf"] == samples["odometry"]
        assert len(samples["odometry_predicted"]) > len(samples["odometry"])
    finally:
        for proc in (player, mapper):
            if proc is not None and proc.poll() is None:
                proc.send_signal(signal.SIGINT)
                try:
                    proc.wait(timeout=8)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()
        node.destroy_node()
        rclpy.shutdown()


if __name__ == "__main__":
    main()
