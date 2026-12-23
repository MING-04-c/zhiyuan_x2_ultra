"""Collect RGB training images from X2 wrists or the head RGB-D camera."""
import argparse
import base64
from contextlib import contextmanager
import json
import math
from pathlib import Path
import re
import shlex
import subprocess
import time

import cv2
import numpy as np

from .snapshot import CAMERAS, output_root, save_frames


@contextmanager
def wrist_stream(args):
    sides = list(CAMERAS) if args.side == 'both' else [args.side]
    serials = [CAMERAS[side] for side in sides]
    worker = Path(__file__).with_name('pc2_capture.py').read_bytes()
    remote = shlex.join(['python3', '-u', '-', '--stream', *serials])
    command = ['ssh', '-T', '-o', 'ConnectTimeout=5', '-o', 'ServerAliveInterval=5',
               '-o', 'ServerAliveCountMax=2', '--', args.host, remote]
    with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        try:
            child.stdin.write(worker)
            child.stdin.close()

            def receive():
                line = child.stdout.readline()
                if not line:
                    raise RuntimeError('PC2 视频流结束，请检查 SSH、相机占用和序列号')
                frames = json.loads(line)
                if [item['serial'] for item in frames] != serials:
                    raise ValueError('相机序列号不匹配')
                return frames, sides

            yield receive
        finally:
            child.terminate()
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                child.kill()


@contextmanager
def head_stream():
    import rclpy
    from rclpy.qos import qos_profile_sensor_data
    from sensor_msgs.msg import CompressedImage

    topic = '/aima/hal/sensor/rgbd_head_front/rgb_image/compressed'
    rclpy.init(args=[])
    node = rclpy.create_node('x2_head_collect')
    messages = []
    try:
        node.create_subscription(CompressedImage, topic, messages.append, qos_profile_sensor_data)

        def receive():
            deadline = time.monotonic() + 10
            while not messages:
                rclpy.spin_once(node, timeout_sec=0.1)
                if time.monotonic() >= deadline:
                    raise RuntimeError(f'10 秒未收到 {topic}')
            msg = messages.pop()
            messages.clear()
            stamp = msg.header.stamp
            return [dict(serial='rgbd_head_front', device=topic, frame_id=msg.header.frame_id,
                         stamp_ros_ns=stamp.sec * 10**9 + stamp.nanosec,
                         jpeg=base64.b64encode(msg.data).decode('ascii'))], ['head']

        yield receive
    finally:
        node.destroy_node()
        rclpy.try_shutdown()


def collect(args, receive):
    saved = 0
    next_save = 0
    while saved < args.count:
        frames, sides = receive()
        views = []
        for frame, side in zip(frames, sides):
            raw = base64.b64decode(frame['jpeg'], validate=True)
            image = cv2.imdecode(np.frombuffer(raw, np.uint8), cv2.IMREAD_COLOR)
            if image is None:
                raise ValueError('JPEG 解码失败')
            frame['height'], frame['width'] = image.shape[:2]
            frame['collection'] = args.label
            if args.preview:
                view = cv2.resize(image, (640, 480))
                cv2.putText(view, f'{side}  {args.label}  {saved}/{args.count}', (12, 32),
                            cv2.FONT_HERSHEY_SIMPLEX, .75, (0, 255, 255), 2)
                views.append(view)
        if args.preview:
            cv2.imshow('X2 capture | SPACE save | Q exit', np.hstack(views))
            key = cv2.waitKey(1) & 255
            if key in (27, ord('q')):
                break
            if args.manual and key != 32:
                continue
        if time.monotonic() < next_save:
            continue
        path, _ = save_frames(frames, sides, args.output_dir / args.label)
        saved += 1
        print(f'[{saved}/{args.count}] {path}', flush=True)
        next_save = time.monotonic() + (0 if args.manual else args.interval)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--side', choices=['left', 'right', 'both', 'head'], default='right')
    parser.add_argument('--host', default='agi@10.0.1.41')
    parser.add_argument('--label', default='unlabeled')
    parser.add_argument('--count', type=int, default=30)
    parser.add_argument('--interval', type=float, default=1)
    parser.add_argument('--output-dir', type=Path, default=output_root() / 'snacks')
    parser.add_argument('--preview', action='store_true')
    parser.add_argument('--manual', action='store_true', help='Preview and save with space')
    args = parser.parse_args()
    args.preview = args.preview or args.manual
    if not re.fullmatch(r'[\w-]+', args.label):
        parser.error('商品名请使用汉字、字母、数字、下划线或短横线')
    if args.count < 1 or not math.isfinite(args.interval) or args.interval < 0:
        parser.error('采集次数必须为正，间隔必须为非负有限数')
    try:
        with (head_stream() if args.side == 'head' else wrist_stream(args)) as receive:
            collect(args, receive)
    except KeyboardInterrupt:
        return 130
    except (OSError, ValueError, RuntimeError, cv2.error) as exc:
        parser.exit(1, f'{exc}\n')
    finally:
        if args.preview:
            cv2.destroyAllWindows()
