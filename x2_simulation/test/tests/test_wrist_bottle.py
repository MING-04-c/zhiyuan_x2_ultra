from collections import deque
from pathlib import Path
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'src/x2_pick_place/tools'))
from wrist_bottle import analyze, describe, replay


def cylinder():
    row, col = np.indices((240, 320))
    ray = (col - 160) / 300
    distance = .25
    radius = .03
    discriminant = radius**2 - ray**2 * (distance**2 - radius**2)
    depth = np.where(discriminant >= 0, (distance - np.sqrt(discriminant.clip(0))) / (1 + ray**2), .48)
    xyz = np.stack((ray * depth, (row - 120) * depth / 300, depth), axis=-1)
    image = np.zeros(xyz.shape, np.uint8)
    image[110:131, 140:181] = [190, 90, 25]
    transform = np.array([[0., -1., 0., .01], [1., 0., 0., -.02], [0., 0., 1., -.2], [0., 0., 0., 1.]])
    return dict(image=image, xyz=xyz, k=[300, 0, 160, 0, 300, 120, 0, 0, 1], serial='412622271105',
                tcp_from_optical=transform, diameter_mm=60., down_mm=10., skew_ms=2., age_ms=120.,
                clock_error_ns=1000000, source='synthetic', stamp_ns=1000000000)


def test_replay_axes_and_timing(tmp_path):
    history = deque(maxlen=3)
    sample = cylinder()
    for index in range(3):
        sample['stamp_ns'] += 250000000
        np.savez_compressed(tmp_path / f'{index}.npz', **sample)
    for index, frame in enumerate(replay(tmp_path)):
        view, report = analyze(frame, history)
        assert ('error_mm' in report) == (index == 2), report
        assert 'synthetic' in describe(frame, report)
    np.testing.assert_allclose(report['error_mm'], [20, -20, 50], atol=.2)
    assert 'error_mm' not in analyze(frame, history)[1]
    assert 'error_mm' not in analyze(dict(frame, age_ms=900), history)[1]
    assert not history


def test_invalid_depth_background_and_ambiguity():
    sample = cylinder()
    history = deque(maxlen=3)
    sample['image'][20:40, 30:70] = [190, 90, 25]
    assert '2 个' in analyze(sample, history)[1]['status']
    sample['selection'] = [160, 120]
    assert '等待' in analyze(sample, history)[1]['status']
    sample['xyz'][110:131, 140:181] = np.nan
    view, report = analyze(sample, history)
    assert report['valid'] == 0 and not history
    np.testing.assert_equal(view[119, 159], [110, 0, 165])
    row, col = np.indices((240, 320))
    sample['xyz'] = np.stack(((col - 160) * .001, (row - 120) * .001, np.full(row.shape, .3)), axis=-1)
    analyze(sample, history)
    assert not history


def test_clicked_label_background_and_missing_fit():
    sample = cylinder()
    sample['selection'] = (160, 120)
    history = deque(maxlen=3)

    def next_frame(**changes):
        sample['stamp_ns'] += 100_000_000
        return analyze(dict(sample, **changes), history)[1]

    next_frame()
    next_frame()
    expected = next_frame()['error_mm']
    sample['image'][111:130, 0:141] = [190, 90, 25]
    np.testing.assert_allclose(next_frame()['error_mm'], expected)
    blank = np.zeros_like(sample['image'])
    assert 'error_mm' not in next_frame(image=blank)
    np.testing.assert_allclose(next_frame()['error_mm'], expected)
    for _ in range(2):
        assert 'error_mm' not in next_frame(image=blank)
    assert 'error_mm' not in next_frame()
    assert 'error_mm' not in next_frame(age_ms=900)
    assert not history


def test_selected_two_fits_with_intermediate_rejection(monkeypatch):
    import wrist_bottle
    frame = cylinder()
    frame['selection'] = (160, 120)
    history = deque(maxlen=3)
    assert 'error_mm' not in analyze(frame, history)[1]

    def reject(*args, **kwargs):
        raise wrist_bottle.CylinderFitError('圆柱拟合内点不足')

    with monkeypatch.context() as patch:
        patch.setattr(wrist_bottle, 'fit_body', reject)
        frame['stamp_ns'] += 100_000_000
        assert 'error_mm' not in analyze(frame, history)[1]
    frame['stamp_ns'] += 100_000_000
    assert 'error_mm' in analyze(frame, history)[1]
    frame['stamp_ns'] += 100_000_000
    frame['selection'] = (161, 120)
    assert 'error_mm' not in analyze(frame, history)[1]
