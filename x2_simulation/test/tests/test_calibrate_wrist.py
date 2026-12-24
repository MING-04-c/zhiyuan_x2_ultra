import json
from pathlib import Path
import sys

import numpy as np
import pytest
from scipy.spatial.transform import Rotation

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'src/x2_pick_place/tools'))
from calibrate_wrist import calibrate, pivot, register_cloud, wrist_pose
from wrist_bottle import wrist_from_gripper, wrist_from_optical


def dataset(folder):
    optical = wrist_from_optical()
    optical[:3, 3] += [.002, -.003, .008]
    optical[:3, :3] = optical[:3, :3] @ Rotation.from_rotvec([.015, -.01, .008]).as_matrix()
    tcp = wrist_from_gripper()
    tcp[:3, 3] = [.004, -.006, -.191]
    data = dict(serial='412622271105', hand_eye=[], pivot=[])
    rng = np.random.default_rng(17)
    camera_points = np.column_stack((rng.uniform(-.12, .12, 600),
                                     rng.uniform(-.09, .09, 600),
                                     rng.uniform(.42, .58, 600)))
    sample_grid = np.array([(row, col) for row in range(0, 60, 3)
                            for col in range(0, 60, 3)])
    torso_points = camera_points
    for index in range(12):
        split = 'train' if index < 9 else 'test'
        wrist = np.eye(4)
        wrist[:3, :3] = Rotation.from_rotvec(rng.uniform(-.24, .24, 3)).as_matrix()
        wrist[:3, 3] = rng.uniform(-.025, .025, 3)
        if index == 0:
            torso_points = camera_points @ (wrist @ optical)[:3, :3].T + (wrist @ optical)[:3, 3]
        camera_pose = wrist @ optical
        points = (torso_points - camera_pose[:3, 3]) @ camera_pose[:3, :3]
        xyz = np.full((60, 60, 3), np.nan, np.float32)
        count = min(len(points), len(sample_grid))
        xyz[sample_grid[:count, 0], sample_grid[:count, 1]] = points[:count]
        frame = folder / f'frame_{index}.npz'
        np.savez_compressed(frame, serial='412622271105', xyz=xyz,
                            k=[300, 0, 30, 0, 300, 30, 0, 0, 1])
        data['hand_eye'].append(dict(split=split, frame=frame.name, torso_from_wrist=wrist.tolist()))
        pivot_wrist = wrist.copy()
        pivot_wrist[:3, 3] = [.35, -.25, .06] - wrist[:3, :3] @ tcp[:3, 3]
        data['pivot'].append(dict(split=split, torso_from_wrist=pivot_wrist.tolist()))
    return data, optical, tcp


def test_transforms_and_held_out_error(tmp_path):
    data, optical, tcp = dataset(tmp_path)
    manifest = tmp_path / 'poses.json'
    manifest.write_text(json.dumps(data))
    out = tmp_path / 'good'
    assert calibrate(manifest, out)['passed']
    np.testing.assert_allclose(np.loadtxt(out / 'wrist_from_optical.txt'), optical, atol=1e-6)
    np.testing.assert_allclose(np.loadtxt(out / 'wrist_from_tcp.txt'), tcp, atol=1e-9)
    np.testing.assert_allclose(np.loadtxt(out / 'tcp_from_optical.txt'), np.linalg.solve(tcp, optical), atol=1e-6)
    data['pivot'][-1]['torso_from_wrist'][0][3] += .02
    data['hand_eye'][-1]['torso_from_wrist'][0][3] += .03
    manifest.write_text(json.dumps(data))
    report = calibrate(manifest, tmp_path / 'bad')
    assert not report['passed']
    assert report['pivot']['test']['distance_mm']['max'] == pytest.approx(20)
    assert report['hand_eye']['test']['distance_mm']['max'] > 20
    assert report['hand_eye']['train']['distance_mm']['max'] < 1e-4
    assert not list((tmp_path / 'bad').glob('*.txt'))


def test_feedback_chain_ends_at_wrist_roll():
    zero = wrist_pose(dict(right_rad=[0.] * 7))
    np.testing.assert_allclose(zero[:3, 3], [.00325961, -.27532481, -.14596715], atol=1e-7)
    rolled = wrist_pose(dict(right_rad=[0.] * 6 + [.3]))
    np.testing.assert_allclose(rolled[:3, 3], zero[:3, 3])
    np.testing.assert_allclose(rolled[:3, :3], Rotation.from_euler('x', .3 - .20945).as_matrix())
    with pytest.raises(ValueError, match='弧度'):
        wrist_pose(dict(right_rad=[0., 0., 0., -70., 0., 0., 0.]))


def test_single_rotation_axis_rejected(tmp_path):
    records = dataset(tmp_path)[0]['pivot']
    for index, record in enumerate(records):
        pose = np.eye(4)
        pose[:3, :3] = Rotation.from_euler('z', .1 * index).as_matrix()
        record['torso_from_wrist'] = pose.tolist()
    with pytest.raises(ValueError, match='旋转变化不足'):
        pivot(records)


def test_depth_registration_rejects_flat_scene():
    rng = np.random.default_rng(22)
    scene = np.column_stack((rng.uniform(-.2, .2, 500),
                             rng.uniform(-.2, .2, 500),
                             np.full(500, .5)))
    with pytest.raises(ValueError, match='近似平面'):
        register_cloud(scene, scene, np.eye(4))




def test_stationary_measurement_with_constant_bias(tmp_path):
    from collect_wrist import save_sample, stationary_pose
    q = [0., 0., 0., -np.deg2rad(65), 0., 0., 0.]
    states = [(t * 1_000_000, q) for t in range(800, 1201, 10)]
    record = stationary_pose(states, 1_000_000_000, 2_000_000)
    record['command_rad'] = [0., 0., 0., -np.deg2rad(70), 0., 0., 0.]
    frame = dict(stamp_ns=900000000, serial='412622271105', xyz=np.ones((60, 60, 3)),
                 k=[300, 0, 30, 0, 300, 30, 0, 0, 1])
    save_sample(tmp_path, 'hand_eye', 'train', record, frame)
    save_sample(tmp_path, 'pivot', 'test', record, None)
    data = json.loads((tmp_path / 'poses.json').read_text())
    for group in ('hand_eye', 'pivot'):
        np.testing.assert_allclose(wrist_pose(data[group][0]), wrist_pose(dict(right_rad=q)))
    assert (tmp_path / data['hand_eye'][0]['frame']).exists()
    with pytest.raises(ValueError, match='过近'):
        save_sample(tmp_path, 'hand_eye', 'test', record, frame)
    with pytest.raises(ValueError, match='中断'):
        stationary_pose(states[:15] + states[25:], 1_000_000_000, 2_000_000)
    states[20] = (1_000_000_000, record['command_rad'])
    with pytest.raises(ValueError, match='未停稳'):
        stationary_pose(states, 1_000_000_000, 2_000_000)


def test_reject_empty_depth_before_manifest(tmp_path):
    from collect_wrist import save_sample
    frame = dict(stamp_ns=900000000, serial='412622271105', xyz=np.zeros((60, 60, 3)),
                 k=[300, 0, 30, 0, 300, 30, 0, 0, 1])
    with pytest.raises(ValueError, match='有效场景点'):
        save_sample(tmp_path, 'hand_eye', 'train', dict(right_rad=[0.] * 7), frame)
    assert not list(tmp_path.glob('*.npz')) and not (tmp_path / 'poses.json').exists()
