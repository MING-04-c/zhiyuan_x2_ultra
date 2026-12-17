"""Record live E1R data and replay only corrected sensor inputs in an isolated ROS domain."""
from contextlib import contextmanager
import os
from pathlib import Path
import shutil
import signal
import subprocess
import time

from real_mapping import (CLOUD, IMU, RAW_CLOUD, RAW_IMU, E1R_CONFIG, NAMESPACE, NEAR_ARGS,
                          map_session)

SCAN = NAMESPACE + "/cloud_registered_lidar"
ODOM = NAMESPACE + "/odometry"


@contextmanager
def process(command, log):
    with log.open("w") as stream:
        child = subprocess.Popen(command, start_new_session=True, stdin=subprocess.DEVNULL,
                                 stdout=stream, stderr=subprocess.STDOUT)
        try:
            yield child
        finally:
            if child.poll() is None:
                os.killpg(child.pid, signal.SIGINT)
                try:
                    child.wait(timeout=20)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait()
                    raise RuntimeError(f"进程退出超时，请检查 {log}")


def check(child, log):
    if child.poll() is not None:
        raise RuntimeError(f"进程提前退出 {log}\n{log.read_text()[-700:]}")


@contextmanager
def record(root, live):
    root.mkdir()
    topics = [SCAN, ODOM]
    if live:
        topics.extend([CLOUD, IMU, RAW_CLOUD, RAW_IMU, "/tf", "/tf_static"])
    log = root / "record.log"
    with process(["ros2", "bag", "record", "-o", str(root / "bag"), "-p", "100",
                  "--max-cache-size", "33554432", *topics], log) as recorder:
        deadline = time.monotonic() + 12
        while "Recording..." not in log.read_text():
            check(recorder, log)
            if time.monotonic() > deadline:
                raise RuntimeError(f"录包启动超时 {log}")
            time.sleep(.2)
        yield recorder
    if not (root / "bag/metadata.yaml").exists():
        raise RuntimeError(f"录包元数据缺失，请检查 {log}")


def capture(root):
    with record(root, live=True) as recorder:
        def monitor(session, node):
            log = root / "record.log"

            def subscribed():
                check(recorder, log)
                messages = log.read_text()
                return all(f"Subscribed to topic '{topic}'" in messages
                           for topic in [SCAN, ODOM, CLOUD, IMU, RAW_CLOUD, RAW_IMU])

            if not session.wait_until(node, subscribed, 12):
                raise RuntimeError(f"录包未订阅所需话题，请检查 {log}")
            print("已开始录包。请确认 RViz 稳定，回到起点同一朝向后停稳，按 Ctrl+C 保存。", flush=True)
            try:
                while True:
                    check(recorder, log)
                    if shutil.disk_usage(root).free < 2 * 1024**3:
                        raise RuntimeError("磁盘剩余不足 2 GiB，结束采集")
                    session.wait_until(node, lambda: False, 1)
            finally:
                # Flush the bag while the original capture routine merges its PCD chunks.
                if recorder.poll() is None:
                    os.killpg(recorder.pid, signal.SIGINT)

        map_session(root / "live", capture=monitor, single_source=True)


def replay(bag, root):
    # No recorded TF, control commands, or previous pose estimates enter this graph.
    from ament_index_python.packages import get_package_prefix
    mapper = Path(get_package_prefix("spark_fast_lio")) / "lib/spark_fast_lio/spark_lio_mapping"
    params = {"common.map_frame": "x2_real_map", "common.lidar_frame": "lidar_chest_front",
              "common.imu_frame": "lidar_imu_chest_front", "common.base_frame": "lidar_chest_front",
              "common.visualization_frame": "base", "preprocess.timestamp_unit": "0",
              "gravity_alignment.enable_gravity_alignment": "false", "pcd_save.pcd_save_en": "false",
              "publish.scan_lidarframe_pub_en": "true"}
    cmd = [str(mapper), "--ros-args", "--params-file", str(E1R_CONFIG), "-r",
           f"__ns:={NAMESPACE}", "-r", f"lidar:={CLOUD}", "-r", f"imu:={IMU}"]
    cmd.extend(NEAR_ARGS)
    for key, value in params.items():
        cmd.extend(["-p", f"{key}:={value}"])
    with record(root, live=False) as recorder, process(cmd, root / "mapper.log") as lio:
        deadline = time.monotonic() + 12
        while not all(t in (root / "record.log").read_text() for t in (SCAN, ODOM)):
            check(lio, root / "mapper.log")
            check(recorder, root / "record.log")
            if time.monotonic() > deadline:
                raise RuntimeError(f"回放录包等待超时 {root}")
            time.sleep(.2)
        with process(["ros2", "bag", "play", str(bag), "--delay", "2", "--disable-keyboard-controls",
                      "--topics", CLOUD, IMU], root / "player.log") as player:
            while player.poll() is None:
                check(lio, root / "mapper.log")
                check(recorder, root / "record.log")
                time.sleep(.3)
            if player.returncode:
                raise RuntimeError(f"回放失败 {root / 'player.log'}")
            time.sleep(1)
            check(lio, root / "mapper.log")
            check(recorder, root / "record.log")
