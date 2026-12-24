"""Sent to PC2 via SSH. One JSON line per sampling round."""
import base64
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing, contextmanager, ExitStack
import json
import os
import select
import struct
import re
import subprocess
import tempfile
import sys
import threading
import time


@contextmanager
def open_camera(serial):
    import cv2

    path = preview_device(serial, 4)
    camera = cv2.VideoCapture(path, cv2.CAP_V4L2)
    try:
        if not camera.isOpened():
            raise RuntimeError(f'D405 {serial}: cannot open {path}')
        camera.set(cv2.CAP_PROP_FOURCC, cv2.VideoWriter_fourcc(*'YUYV'))
        camera.set(cv2.CAP_PROP_FRAME_WIDTH, 640)
        camera.set(cv2.CAP_PROP_FRAME_HEIGHT, 480)
        camera.set(cv2.CAP_PROP_FPS, 15)
        yield camera, serial, path
    finally:
        camera.release()


def read_frame(device):
    import cv2

    camera, serial, path = device
    ok, frame = camera.read()
    timestamp = time.time_ns()
    if not ok:
        raise RuntimeError(f'D405 {serial}: no image')
    ok, jpeg = cv2.imencode('.jpg', frame)
    if not ok:
        raise RuntimeError(f'D405 {serial}: JPEG encoding failed')
    return dict(serial=serial, device=path, width=frame.shape[1], height=frame.shape[0],
                captured_pc2_unix_ns=timestamp, jpeg=base64.b64encode(jpeg).decode('ascii'))


def warmup(device):
    for _ in range(7):
        device[0].read()


WRISTS = {'243223071283', '412622271105'}
RIGHT_WRIST_SERIAL = '412622271105'


def preview_device(serial, index, sys_video=Path('/sys/class/video4linux'), dev=Path('/dev')):
    links = list((dev / 'v4l/by-id').glob(f'*{serial}-video-index{index}'))
    links = [link for link in links if link.exists()]
    if len(links) == 1:
        return str(links[0])
    if len(links) > 1:
        raise RuntimeError(f'D405 {serial}：同一序列号匹配到多个设备')

    # Group by physical USB device, even when a particular video node is late.
    cameras = {}
    for node in sys_video.glob('video*'):
        for port in node.resolve().parents:
            if not (port / 'idVendor').is_file():
                continue
            if ((port / 'idVendor').read_text().strip(),
                (port / 'idProduct').read_text().strip()) == ('8086', '0b5b'):
                serial_file = port / 'serial'
                actual = serial_file.read_text().strip() if serial_file.exists() else ''
                if port not in cameras:
                    cameras[port] = (actual, [])
                if (node / 'index').read_text().strip() == str(index):
                    cameras[port][1].append(dev / node.name)
            break
    matches = [nodes for actual, nodes in cameras.values() if actual == serial]
    identities = {actual for actual, _ in cameras.values()}
    if (not matches and serial in WRISTS and len(cameras) == 2
            and identities == ((WRISTS - {serial}) | {''})):
        matches = [nodes for actual, nodes in cameras.values() if not actual]
    # Right is the selected physical arm. The D405 may be replaced, so its
    # hardware serial can differ from the camera originally mounted there.
    # Associate a serial-mismatched device only when exactly one D405 exists.
    if serial == RIGHT_WRIST_SERIAL and len(cameras) == 1 and not identities.intersection(WRISTS):
        matches = [nodes for _, nodes in cameras.values()]
    if not cameras:
        raise RuntimeError('未检测到 D405，等待 USB 重新连接')
    if len(matches) != 1 or len(matches[0]) != 1:
        raise RuntimeError(f'D405 {serial}：等待可唯一识别的 index{index} 相机节点')
    return str(matches[0][0])


def capture_layout(report, fourcc):
    # Read the format negotiated on the same handle that is streaming.
    dimensions = re.search(rb'Width/Height\s*:\s*(\d+)/(\d+)', report)
    pixel = re.search(rb"Pixel Format\s*:\s*'([^']+)'", report)
    line = re.search(rb'Bytes per Line\s*:\s*(\d+)', report)
    if not (dimensions and pixel and line):
        raise RuntimeError('v4l2-ctl 未返回完整的图像格式')
    width, height = map(int, dimensions.groups())
    stride = int(line[1])
    if (width, height) != (640, 480) or pixel[1] != fourcc or not width * 2 <= stride <= 8192:
        raise RuntimeError(f'相机协商格式异常 {pixel[1]!r} {width}x{height} stride={stride}')
    return width, height, stride


def camera_packets(device, fourcc, stop):
    # Let v4l2-ctl negotiate the D405 profile as in the original working
    # preview. --stream-to-hdr preserves the actual size of each USB frame.
    with ExitStack() as stack:
        read_fd, write_fd = os.pipe()
        stack.callback(os.close, read_fd)
        with os.fdopen(write_fd, 'wb') as writer:
            report = stack.enter_context(tempfile.TemporaryFile())
            child = subprocess.Popen([
                'stdbuf', '-oL', 'v4l2-ctl', '-d', device,
                f'--set-fmt-video=width=640,height=480,pixelformat={fourcc.decode()}',
                '--get-fmt-video', '--stream-mmap=4',
                f'--stream-to-hdr=/dev/fd/{writer.fileno()}',
            ], pass_fds=(writer.fileno(),), stdout=report, stderr=subprocess.PIPE,
               env=dict(os.environ, LC_ALL='C'))
        # Drain progress markers without letting a long preview fill a pipe.
        last_error = bytearray()
        def read_errors():
            for chunk in iter(lambda: child.stderr.read1(1024), b''):
                last_error.extend(chunk.strip(b'<> \r\n'))
                del last_error[:-1024]
        reader = threading.Thread(target=read_errors, daemon=True)
        reader.start()
        pending = bytearray()
        layout = None
        deadline = time.monotonic() + 3
        try:
            while not stop.is_set():
                if time.monotonic() >= deadline:
                    raise RuntimeError('连续 3 秒未收到有效图像')
                if not select.select([read_fd], [], [], 0.2)[0]:
                    continue
                chunk = os.read(read_fd, 65536)
                if not chunk:
                    reader.join(timeout=0.3)
                    detail = last_error.decode(errors='replace').strip()
                    # v4l2-ctl can also report an ioctl failure on stdout.
                    errors = [line for line in os.pread(report.fileno(), 4096, 0).splitlines()
                              if b'failed' in line.lower() or b'error' in line.lower()]
                    if errors:
                        detail = errors[-1].decode(errors='replace')
                    raise RuntimeError(f'v4l2-ctl 取流结束：{detail or "设备未送出后续帧"}')
                pending.extend(chunk)
                if layout is None:
                    layout = capture_layout(os.pread(report.fileno(), 8192, 0), fourcc)
                width, height, stride = layout
                while len(pending) >= 8:
                    magic, used = struct.unpack_from('>4sI', pending)
                    if magic != b'rdhV' or used > 8 * 1024 * 1024:
                        raise RuntimeError('v4l2-ctl 帧头异常')
                    if len(pending) < 8 + used:
                        break
                    data = pending[8:8 + used]
                    del pending[:8 + used]
                    image = unpack_frame(data, used, 0, width, height, stride, fourcc == b'Z16 ')
                    if image is not None:
                        deadline = time.monotonic() + 3
                        yield image
        finally:
            if child.poll() is None:
                child.kill()
            child.wait()
            reader.join()
            child.stderr.close()


def unpack_frame(data, used, flags, width, height, stride, is_depth):
    import numpy as np

    # bytesused is per buffer. Never fill a short row with the next frame.
    required = (height - 1) * stride + width * 2
    if flags & 0x40 or used < required or used > len(data):  # V4L2_BUF_FLAG_ERROR
        return None
    rows = np.ndarray((height, width * 2), np.uint8, buffer=data, strides=(stride, 1))
    if is_depth:
        return rows.view('<u2').copy()
    if not rows.any():
        return None
    return rows.reshape(height, width, 2).copy()


def preview_frames(serial, kind, stop):
    import cv2

    is_depth = kind == 'depth'
    index, fourcc = (0, b'Z16 ') if is_depth else (4, b'YUYV')
    device = preview_device(serial, index)
    next_frame = 0.0
    with closing(camera_packets(device, fourcc, stop)) as packets:
        for image in packets:
            now = time.monotonic()
            if now < next_frame:
                continue
            next_frame = max(next_frame + 0.1, now)
            field, extension = ('png', '.png') if is_depth else ('jpeg', '.jpg')
            if not is_depth:
                image = cv2.cvtColor(image, cv2.COLOR_YUV2BGR_YUYV)
            ok, encoded = cv2.imencode(extension, image)
            if not ok:
                raise RuntimeError(f'D405 {serial}：{kind} 图像编码失败')
            yield {field: base64.b64encode(encoded).decode('ascii')}


def preview(serials, rgb_only=False, refreshable=False):
    import cv2

    output = threading.Lock()
    stop = threading.Event()

    generations = dict.fromkeys(serials, "0")
    if refreshable:
        def requests():
            for line in sys.stdin:
                fields = line.split()
                if (len(fields) == 3 and fields[0] == "refresh"
                        and fields[1] in generations and fields[2].isdecimal()):
                    generations[fields[1]] = fields[2]
            stop.set()
        threading.Thread(target=requests, daemon=True).start()

    def send(serial, kind, item):
        with output:
            print(json.dumps([dict(item, serial=serial, kind=kind)]), flush=True)

    def capture(serial, kind, ready, started):
        try:
            ready.wait()
            while not stop.is_set():
                try:
                    generation = generations[serial]
                    with closing(preview_frames(serial, kind, stop)) as frames:
                        for index, item in enumerate(frames):
                            if refreshable:
                                if generations[serial] != generation:
                                    break
                                item["generation"] = generation
                            if index == 2:
                                started.set()
                            send(serial, kind, item)
                except BrokenPipeError:
                    raise
                except (OSError, RuntimeError, cv2.error) as exc:
                    send(serial, kind, {'error': f'{serial} {kind}：{exc}，2 秒后重新扫描'})
                finally:
                    started.set()
                if not refreshable or generation == generations[serial]:
                    stop.wait(2)
        except BrokenPipeError:
            stop.set()
        finally:
            started.set()

    readers = []
    ready = threading.Event()
    ready.set()
    kinds = ('color',) if rgb_only else ('depth', 'color')
    for serial in serials:
        for kind in kinds:
            started = threading.Event()
            readers.append(threading.Thread(target=capture, args=(serial, kind, ready, started)))
            ready = started
    for reader in readers:
        reader.start()
    for reader in readers:
        reader.join()


def metric_preview(serials):
    """Publish SDK-aligned pairs and factory calibration on the preview SSH connection."""
    import cv2
    import numpy as np
    import pyrealsense2 as rs

    output = threading.Lock()

    def send(item):
        with output:
            print(json.dumps([item]), flush=True)

    def clock_probe():
        for line in sys.stdin:
            nonce = line.strip()
            if nonce.isdecimal():
                send(dict(clock_probe=nonce, pc2_ns=time.time_ns()))

    threading.Thread(target=clock_probe, daemon=True).start()

    def read(serial):
        pipeline = rs.pipeline()
        config = rs.config()
        config.enable_device(serial)
        config.enable_stream(rs.stream.depth, 640, 480, rs.format.z16, 15)
        config.enable_stream(rs.stream.color, 640, 480, rs.format.bgr8, 15)
        profile = pipeline.start(config)
        try:
            device = profile.get_device()
            if device.get_info(rs.camera_info.serial_number) != serial:
                raise RuntimeError("腕相机序列号不匹配")
            for sensor in device.query_sensors():
                if sensor.supports(rs.option.global_time_enabled):
                    sensor.set_option(rs.option.global_time_enabled, 1)
            scale = device.first_depth_sensor().get_depth_scale()
            align = rs.align(rs.stream.color)
            pointcloud = rs.pointcloud()
            last = 0.
            while True:
                frames = pipeline.wait_for_frames(2500)
                now = time.monotonic()
                if now - last < (.115 if len(serials) == 1 else .25):
                    continue
                raw, color = frames.get_depth_frame(), frames.get_color_frame()
                if not raw or not color:
                    continue
                domain = color.get_frame_timestamp_domain()
                if raw.get_frame_timestamp_domain() != domain:
                    continue
                skew = abs(color.get_timestamp() - raw.get_timestamp())
                if skew > 15:
                    continue
                depth = align.process(frames).get_depth_frame()
                if not depth:
                    continue
                intr = color.profile.as_video_stream_profile().get_intrinsics()
                rgb = np.asanyarray(color.get_data())
                points = pointcloud.calculate(depth)
                xyz = np.asarray(points.get_vertices()).view(np.float32).reshape(rgb.shape)
                valid = np.isfinite(xyz).all(axis=2) & (xyz[:, :, 2] > 0) & (xyz[:, :, 2] < 2)
                packed = np.zeros(rgb.shape, np.uint16)
                packed[valid] = np.clip(np.rint(xyz[valid]*1000) + 32768, 1, 65535).astype(np.uint16)
                ok1, jpg = cv2.imencode(".jpg", rgb)
                ok2, png = cv2.imencode(".png", packed)
                if not ok1 or not ok2:
                    continue
                last = now if len(serials) == 1 else time.monotonic()
                send(dict(serial=serial, kind="color", jpeg=base64.b64encode(jpg).decode(),
                          xyz_png=base64.b64encode(png).decode(), depth_scale=scale,
                          k=[intr.fx, 0, intr.ppx, 0, intr.fy, intr.ppy, 0, 0, 1],
                          model=str(intr.model).split(".")[-1], coeffs=list(intr.coeffs),
                          captured_ns=round(color.get_timestamp()*1e6), skew_ms=skew,
                          global_time=domain in (rs.timestamp_domain.global_time, rs.timestamp_domain.system_time)))
        finally:
            pipeline.stop()

    def worker(serial):
        while True:
            try:
                read(serial)
            except (RuntimeError, ValueError) as exc:
                send(dict(serial=serial, kind="color", error=str(exc)))
                time.sleep(2)

    with ThreadPoolExecutor(max_workers=len(serials)) as pool:
        list(pool.map(worker, serials))


def main():
    if sys.argv[1] == '--metric-preview':
        if sys.argv[2:3] == ["--rgb-only"]:
            print(json.dumps([dict(metric_unavailable="腕部 RGB 复识别模式")]), flush=True)
            preview(sys.argv[3:], rgb_only=True, refreshable=True)
            return
        try:
            metric_preview(sys.argv[2:])
        except ModuleNotFoundError as exc:
            if exc.name != "pyrealsense2":
                raise
            reason = "PC2 的 python3 缺少 pyrealsense2，已切换腕部 RGB 预览；当前只有彩色图，无法计算腕部 XYZ（mm）"
            print(json.dumps([dict(metric_unavailable=reason)]), flush=True)
            preview(sys.argv[2:], rgb_only=True, refreshable=True)
        return
    if sys.argv[1] == '--preview':
        serials = sys.argv[2:]
        rgb_only = serials[:1] == ['--rgb-only']
        preview(serials[1:] if rgb_only else serials, rgb_only=rgb_only)
        return
    stream = sys.argv[1] == '--stream'
    serials = sys.argv[2:] if stream else sys.argv[1:]
    with ExitStack() as stack:
        devices = [stack.enter_context(open_camera(serial)) for serial in serials]
        with ThreadPoolExecutor(max_workers=len(devices)) as pool:
            list(pool.map(warmup, devices))
            while True:
                print(json.dumps(list(pool.map(read_frame, devices))), flush=True)
                if not stream:
                    break


if __name__ == '__main__':
    try:
        main()
    except BrokenPipeError:
        pass
    except (RuntimeError, ImportError) as exc:
        sys.exit(str(exc))
