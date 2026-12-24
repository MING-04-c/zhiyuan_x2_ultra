"""Offline eye-in-hand and pivot calibration for the X2 right wrist."""
import argparse
import json
from functools import lru_cache
from pathlib import Path
from tempfile import TemporaryDirectory
import xml.etree.ElementTree as ET

import numpy as np
from scipy.optimize import least_squares
from scipy.spatial import cKDTree
from scipy.spatial.transform import Rotation
import cv2

from grasp_geometry import camera, rigid
from wrist_bottle import CAMERAS, ROBOT, wrist_from_gripper, wrist_from_optical


@lru_cache(maxsize=1)
def right_chain():
    joints = {joint.find('child').get('link'): joint for joint in ET.parse(ROBOT).findall('joint')}
    chain = []
    link = 'right_wrist_roll_link'
    while link != 'torso_link':
        joint = joints[link]
        origin = joint.find('origin')
        pose = np.eye(4)
        pose[:3, 3] = np.fromstring(origin.get('xyz'), sep=' ')
        pose[:3, :3] = Rotation.from_euler('xyz', np.fromstring(origin.get('rpy'), sep=' ')).as_matrix()
        axis = np.fromstring(joint.find('axis').get('xyz'), sep=' ')
        chain.append((pose, axis))
        link = joint.find('parent').get('link')
    return chain[::-1]


def wrist_pose(record):
    if ('torso_from_wrist' in record) == ('right_rad' in record):
        raise ValueError('每个样本需指定 torso_from_wrist 或 right_rad 其中一项')
    if 'torso_from_wrist' in record:
        return rigid(record['torso_from_wrist'])
    angles = np.asarray(record['right_rad'], dtype=float)
    if angles.shape != (len(right_chain()),) or not np.isfinite(angles).all() or np.any(abs(angles) > np.pi):
        raise ValueError('right_rad 需要右臂七个实测关节角，单位弧度')
    pose = np.eye(4)
    for (origin, axis), angle in zip(right_chain(), angles):
        pose = pose @ origin
        pose[:3, :3] = pose[:3, :3] @ Rotation.from_rotvec(axis * angle).as_matrix()
    return rigid(pose)


def samples(records):
    wrists = np.stack([wrist_pose(record) for record in records])
    validation = np.array([record['split'] == 'test' for record in records])
    if any(record['split'] not in ('train', 'test') for record in records):
        raise ValueError('split 必须为 train 或 test')
    train = wrists[~validation]
    if len(train) < 4 or validation.sum() < 2:
        raise ValueError('每组至少需要 4 个拟合姿态和 2 个独立验证姿态')
    for index, pose in enumerate(wrists):
        if np.any(np.linalg.norm(wrists[:index] - pose, axis=(1, 2)) < 1e-6):
            raise ValueError('重复腕姿，请使用独立采样')
    relative = train[:, :3, :3] @ train[0, :3, :3].T
    rotations = Rotation.from_matrix(relative).as_rotvec()
    if np.linalg.svd(rotations, compute_uv=False)[1] < np.deg2rad(10):
        raise ValueError('腕姿旋转变化不足，需要绕至少两个不同方向采样')
    return wrists, validation


def statistics(values):
    return dict(mean=float(values.mean()), std=float(values.std()),
                p95=float(np.percentile(values, 95)), max=float(values.max()))


def evaluate(positions, reference, validation, angles=None):
    report = {}
    for name, mask in [('train', ~validation), ('test', validation)]:
        delta = (positions[mask] - reference) * 1000
        metrics = dict(count=len(delta), bias_xyz_mm=delta.mean(axis=0).tolist(),
                       std_xyz_mm=delta.std(axis=0).tolist(), distance_mm=statistics(np.linalg.norm(delta, axis=1)),
                       residuals_xyz_mm=delta.tolist())
        if angles is not None:
            metrics['angle_deg'] = statistics(angles[mask])
        report[name] = metrics
    return report


def depth_points(path, roi):
    with np.load(path, allow_pickle=False) as frame:
        if str(frame['serial']) != CAMERAS['right']:
            raise ValueError(f'{path} 非右腕 D405 数据')
        xyz = np.asarray(frame['xyz'], dtype=np.float64)
        camera(frame['k'], xyz.shape[:2])
    if xyz.ndim != 3 or xyz.shape[2] != 3:
        raise ValueError(f'{path} 缺少对齐到彩色图的 XYZ')
    valid = np.isfinite(xyz).all(axis=2) & (xyz[:, :, 2] > .12) & (xyz[:, :, 2] < 1.5)
    if roi is not None:
        polygon = np.asarray(roi, dtype=np.int32)
        if polygon.ndim != 2 or polygon.shape[1] != 2 or len(polygon) < 3:
            raise ValueError(f'{path} roi 需要至少三个图像像素坐标')
        mask = np.zeros(valid.shape, np.uint8)
        cv2.fillPoly(mask, [polygon], 1)
        valid &= mask.astype(bool)
    row, col = np.mgrid[0:xyz.shape[0]:3, 0:xyz.shape[1]:3]
    keep = valid[row, col]
    points = xyz[row[keep], col[keep]]
    if len(points) < 200:
        raise ValueError(f'{path} 只得到 {len(points)} 个有效场景点，至少需要 200 个')
    return points


def rigid_fit(source, target):
    source_center = source.mean(axis=0)
    target_center = target.mean(axis=0)
    u, _, vt = np.linalg.svd((source - source_center).T @ (target - target_center))
    reflection = np.eye(3)
    reflection[-1, -1] = np.linalg.det(vt.T @ u.T)
    transform = np.eye(4)
    transform[:3, :3] = vt.T @ reflection @ u.T
    transform[:3, 3] = target_center - transform[:3, :3] @ source_center
    return transform


def register_cloud(source, target, initial):
    tree = cKDTree(target)
    transform = initial.copy()
    for _ in range(30):
        moved = source @ transform[:3, :3].T + transform[:3, 3]
        distance, index = tree.query(moved, k=1, workers=1)
        cutoff = min(.06, max(.012, float(np.percentile(distance, 70))))
        selected = distance <= cutoff
        if selected.sum() < 150:
            raise ValueError('相邻深度帧静态场景重叠不足')
        update = rigid_fit(source[selected], target[index[selected]])
        change = np.linalg.norm(update[:3, 3] - transform[:3, 3])
        angle = Rotation.from_matrix(update[:3, :3] @ transform[:3, :3].T).magnitude()
        transform = update
        if change < .0001 and angle < np.deg2rad(.02):
            break
    moved = source @ transform[:3, :3].T + transform[:3, 3]
    distance = tree.query(moved, k=1, workers=1)[0]
    inside = distance <= .01
    if inside.mean() < .2 or inside.sum() < 150:
        raise ValueError('深度 ICP 静态场景重叠率低于 20%')
    if np.linalg.svd(np.cov(target.T), compute_uv=False)[2] < .0004:
        raise ValueError('标定场景近似平面，请增加深度层次和立体结构')
    return transform, distance[inside], float(inside.mean())


def hand_eye(data, folder):
    records = data['hand_eye']
    wrists, validation = samples(records)
    clouds = [depth_points((folder / item['frame']).resolve(), item.get('roi')) for item in records]
    pairs = []
    initial = wrist_from_optical()
    for first in range(len(records)):
        for second in range(first + 1, len(records)):
            if validation[first] and validation[second]:
                continue
            predicted = np.linalg.solve(
                initial,
                np.linalg.solve(wrists[second], wrists[first]) @ initial,
            )
            observed, residual, overlap = register_cloud(clouds[first], clouds[second], predicted)
            pairs.append((first, second, observed, residual, overlap))

    train_pairs = [pair for pair in pairs if not validation[pair[0]] and not validation[pair[1]]]
    test_pairs = [pair for pair in pairs if validation[pair[0]] or validation[pair[1]]]
    if len(train_pairs) < 6 or len(test_pairs) < 2:
        raise ValueError('深度手眼标定需要至少 6 个训练帧对和 2 个留出帧对')

    def correction(parameters):
        transform = np.eye(4)
        transform[:3, :3] = Rotation.from_rotvec(parameters[3:]).as_matrix()
        transform[:3, 3] = parameters[:3]
        return initial @ transform

    def residual(parameters, selected):
        optical = correction(parameters)
        values = []
        for first, second, measured, _, _ in selected:
            predicted = np.linalg.solve(
                optical,
                np.linalg.solve(wrists[second], wrists[first]) @ optical,
            )
            error = np.linalg.solve(measured, predicted)
            values.extend(error[:3, 3])
            values.extend(Rotation.from_matrix(error[:3, :3]).as_rotvec() * .15)
        return values

    fit = least_squares(residual, np.zeros(6), args=(train_pairs,), loss='soft_l1',
                        f_scale=.003, max_nfev=200, x_scale='jac')
    if not fit.success or np.linalg.matrix_rank(fit.jac, tol=1e-5) < 6:
        raise ValueError('深度场景或腕姿变化不足以唯一确定六自由度手眼外参')
    optical = rigid(correction(fit.x))
    report = {}
    for name, selected in [('train', train_pairs), ('test', test_pairs)]:
        translation = []
        angle = []
        for first, second, measured, _, _ in selected:
            predicted = np.linalg.solve(
                optical,
                np.linalg.solve(wrists[second], wrists[first]) @ optical,
            )
            error = np.linalg.solve(measured, predicted)
            translation.append(np.linalg.norm(error[:3, 3]) * 1000)
            angle.append(np.rad2deg(Rotation.from_matrix(error[:3, :3]).magnitude()))
        report[name] = dict(count=len(selected), distance_mm=statistics(np.asarray(translation)),
                            angle_deg=statistics(np.asarray(angle)))
    report['depth_registration'] = [
        dict(first=first, second=second, overlap=overlap,
             rmse_mm=float(np.sqrt(np.mean(residual ** 2)) * 1000))
        for first, second, _, residual, overlap in pairs
    ]
    return optical, report


def pivot(records):
    wrists, validation = samples(records)
    train = wrists[~validation]
    design = np.vstack([np.column_stack((pose[:3, :3], -np.eye(3))) for pose in train])
    solution, _, rank, _ = np.linalg.lstsq(design, -train[:, :3, 3].ravel(), rcond=None)
    if rank < 6:
        raise ValueError('支点约束不足')
    transform = wrist_from_gripper()
    transform[:3, 3] = solution[:3]
    positions = wrists[:, :3, :3] @ solution[:3] + wrists[:, :3, 3]
    report = evaluate(positions, solution[3:], validation)
    report['gripper_from_tcp_mm'] = (np.linalg.solve(wrist_from_gripper(), transform)[:3, 3] * 1000).tolist()
    return transform, report


def calibrate(manifest, output):
    if output.exists():
        raise ValueError('输出目录已存在，请指定新目录')
    data = json.loads(manifest.read_text(encoding='utf-8'))
    if data['serial'] != CAMERAS['right']:
        raise ValueError('右腕相机序列号不匹配')
    optical, eye_report = hand_eye(data, manifest.parent)
    tcp, pivot_report = pivot(data['pivot'])
    passed = all(eye_report[split]['distance_mm']['max'] <= 5 and
                 eye_report[split]['angle_deg']['max'] <= 2 and
                 pivot_report[split]['distance_mm']['max'] <= 5 for split in ('train', 'test'))
    report = dict(serial=data['serial'], passed=passed, hand_eye=eye_report, pivot=pivot_report,
                  limits=dict(distance_mm=5, angle_deg=2), tcp_axes='R_omnipicker_base_link')
    output.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=output.parent) as temp:
        stage = Path(temp) / 'result'
        stage.mkdir()
        (stage / 'report.json').write_text(json.dumps(report, indent=2, allow_nan=False) + '\n', encoding='utf-8')
        if passed:
            np.savetxt(stage / 'wrist_from_optical.txt', optical)
            np.savetxt(stage / 'wrist_from_tcp.txt', tcp)
            np.savetxt(stage / 'tcp_from_optical.txt', rigid(np.linalg.solve(tcp, optical)))
        stage.rename(output)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('manifest', type=Path)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    try:
        report = calibrate(args.manifest, args.out)
    except (OSError, KeyError, TypeError, ValueError, cv2.error, np.linalg.LinAlgError) as exc:
        parser.exit(1, f'标定失败 · {exc}\n')
    for name in ('hand_eye', 'pivot'):
        result = report[name]['test']['distance_mm']
        print(f"{name} 留出距离误差 P95 {result['p95']:.3f} mm，最大 {result['max']:.3f} mm")
    print(args.out / 'report.json')
    if not report['passed']:
        parser.exit(1, '残差超限，仅保存报告\n')


if __name__ == '__main__':
    main()
