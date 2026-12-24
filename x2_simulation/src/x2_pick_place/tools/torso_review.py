"""Read-only paired head/wrist snapshot review in torso_link."""
from pathlib import Path
import subprocess
import threading
import time

import numpy as np
from scipy.spatial import cKDTree
from scipy.spatial.transform import Rotation
from geometry_msgs.msg import Point
from visualization_msgs.msg import Marker, MarkerArray

from wrist_step import Feedback, Geometry, ObservationPath, camera_in_torso, capture, robot_node, rclpy
from grasp_geometry import scene_points

CACHE = Path('/workspace/.cache')


def transform(pose, xyz):
    return xyz @ pose[:3, :3].T + pose[:3, 3]


def review(scene, q, grip, xyz, mount, error):
    geometry = Geometry()
    wrist = camera_in_torso(geometry, q, 1, np.eye(4))
    observed = scene['torso_from_right_wrist']
    shift = np.linalg.norm(wrist[:3, 3] - observed[:3, 3]) * 1000
    angle = Rotation.from_matrix(wrist[:3, :3].T @ observed[:3, :3]).magnitude()
    if shift > 8 or angle > np.deg2rad(2):
        raise ValueError(f'关节与双目 TF 不一致 {shift:.1f} mm / {np.degrees(angle):.1f}°')
    tcp = np.eye(4)
    origin, rotation = geometry.pose(q, 1)
    tcp[:3, :3] = rotation
    tcp[:3, 3] = origin + .135 * rotation[:, 2]
    optical = tcp @ mount
    target = transform(tcp, error / 1000)
    head = scene_points(scene)
    path = ObservationPath(q, 1, head, np.linalg.solve(wrist, optical), grip)
    sample = xyz[::4, ::4].reshape(-1, 3)
    valid = np.isfinite(sample).all(axis=1) & (sample[:, 2] > .07) & (sample[:, 2] < .65)
    cloud = transform(optical, sample[valid])
    if len(cloud) < 100:
        raise ValueError('腕部点云不足')
    # Use the exact same boxes and margins as the trajectory checker.
    near = np.zeros(len(path.scene_points), dtype=bool)
    boxes = []
    counts = {}
    for geom in path.geoms:
        center, rot, size = path.box(geom)
        boxes.append(np.r_[center, Rotation.from_matrix(rot).as_quat(), 2*size])
        mask = path.near_box(center, rot, size)
        if len(mask):
            near[mask] = True
            name = path.model.body(int(path.model.geom_bodyid[geom])).name
            counts[name] = counts.get(name, 0) + len(mask)
    # Surface agreement is a diagnostic only. Do not register on the bottle alone.
    local = cloud[np.linalg.norm(cloud - target, axis=1) < .065]
    distances = cKDTree(path.scene_points).query(local)[0]
    residual = np.median(distances)*1000 if len(local) >= 30 else np.nan
    print('模型附近点数', counts, '目标附近腕点数', len(local), flush=True)
    print('目标 torso_link mm', (target*1000).round(1), flush=True)
    return dict(head=path.scene_points[~near], alerts=path.scene_points[near],
                arm=head[path.inside_robot], wrist=cloud, boxes=np.array(boxes),
                tcp=tcp, optical=optical, target=target, shift=shift,
                angle=np.degrees(angle), residual=residual)


def markers(data):
    result = MarkerArray()

    def add(kind, color, scale, pos=(0., 0., 0.)):
        marker = Marker()
        marker.header.frame_id = 'torso_link'
        marker.ns = 'paired'
        marker.id = len(result.markers)
        marker.type = kind
        marker.pose.orientation.w = 1.
        marker.pose.position = Point(x=float(pos[0]), y=float(pos[1]), z=float(pos[2]))
        marker.scale.x, marker.scale.y, marker.scale.z = map(float, scale)
        marker.color.r, marker.color.g, marker.color.b, marker.color.a = map(float, color)
        result.markers.append(marker)
        return marker

    for key, color, size in [('head', (.3,.7,1,1), .005), ('wrist', (.1,1,.45,1), .003),
                             ('arm', (.7,.7,.7,1), .005), ('alerts', (1,.1,.1,1), .011)]:
        marker = add(Marker.POINTS, color, [size]*3)
        marker.points = [Point(x=float(x), y=float(y), z=float(z)) for x,y,z in data[key]]
    for box in data['boxes']:
        marker = add(Marker.CUBE, (.9,.8,.6,.23), box[7:], box[:3])
        rot = marker.pose.orientation
        rot.x, rot.y, rot.z, rot.w = map(float, box[3:7])
    add(Marker.SPHERE, (1,1,0,1), [.018]*3, data['target'])
    for key in ('tcp', 'optical', 'torso_from_camera'):
        pose = data[key]
        for axis in np.eye(3):
            marker = add(Marker.ARROW, [*axis,1.], [.003,.007,.012])
            marker.points = [Point(x=float(x), y=float(y), z=float(z))
                             for x,y,z in (pose[:3,3], transform(pose, .06*axis))]
    return result


def collect(node, samples, stop):
    fb = Feedback(node)
    scene = capture(node)
    stamp = scene['rgb_ns']
    deadline = time.monotonic() + 2
    reason = '等待头腕同步，请保持点选目标稳定'
    while time.monotonic() < deadline and not stop.is_set():
        rclpy.spin_once(node, timeout_sec=.01)
        try:
            _, _, q, grip = fb.read()
        except ValueError as exc:
            reason = str(exc)
            continue
        choices = samples.copy()
        if not choices:
            continue
        frame, error = min(choices, key=lambda pair: abs(pair[0]['stamp_ns'] - stamp))
        delta = abs(frame['stamp_ns']-stamp)
        if delta + frame['clock_error_ns'] > 150_000_000:
            reason = f'头腕时间差 {delta/1e6:.0f} ms 超限，重新采集'
            continue
        arm = fb.samples['arm'][1].header.stamp
        arm_ns = arm.sec*10**9 + arm.nanosec
        if abs(arm_ns-stamp) > 1_000_000_000:
            raise ValueError('关节反馈与头部采图相差超过 1 秒')
        data = review(scene, q, grip, frame['xyz'], frame['tcp_from_optical'], error)
        data.update(torso_from_camera=scene['torso_from_camera'], head_ns=stamp,
                    wrist_ns=frame['stamp_ns'], arm_ns=arm_ns, q=q, grip=grip)
        return data
    raise ValueError(reason)


class Review:
    def __init__(self):
        self.samples = __import__('collections').deque(maxlen=20)
        self.stop = threading.Event()
        self.thread = None
        self.status = '左键点选蓝标，稳定后点击联合检查'

    def start(self):
        if self.thread and self.thread.is_alive():
            return
        self.status = '正在采集头部双目、右腕和关节…'
        self.samples.clear()
        self.thread = threading.Thread(target=self.run)
        self.thread.start()

    def run(self):
        try:
            with robot_node() as node:
                data = collect(node, self.samples, self.stop)
                if self.stop.is_set():
                    return
                output = CACHE / f"torso_review_{data['head_ns']}.npz"
                np.savez_compressed(output, **data)
                print(output, flush=True)
                delta = abs(data['head_ns']-data['wrist_ns'])/1e6
                self.status = (f"头腕差 {delta:.0f} ms · 腕 TF 差 {data['shift']:.1f} mm · "
                               f"近臂点 {len(data['alerts'])} · 表面距离中位数 {data['residual']:.1f} mm")
                pub = node.create_publisher(MarkerArray, '/x2/torso_review', 1)
                message = markers(data)
                config = Path(__file__).with_suffix('.rviz')
                with subprocess.Popen(['rviz2', '-d', str(config)]) as viewer:
                    try:
                        while viewer.poll() is None and not self.stop.is_set():
                            pub.publish(message)
                            self.stop.wait(.5)
                    finally:
                        if viewer.poll() is None:
                            viewer.terminate()
        except Exception as exc:
            self.status = f'联合检查失败 · {exc}'
            print(self.status, flush=True)
