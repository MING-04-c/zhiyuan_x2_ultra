"""Offline wrist RGB-D -> IK -> settled feedback, without ROS nodes."""
from pathlib import Path
import sys

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'src/x2_pick_place/tools'))
from sim_bottle_servo import simulate
from bottle_servo import BottleServo


def test_partial_response_and_fixed_offset():
    result = simulate(15, response=.8)
    assert result['phase'] == 'done', result.get('reason')
    assert 19 <= result['lift_mm'] <= 21
    assert np.max(np.abs(result['actual_close_error_mm'])) < 2
    rows = result['trace']
    np.testing.assert_allclose(rows[0]['error_mm'], [70, -14, 12], atol=1)
    assert rows[0]['command_deg'][3] - rows[0]['measured_deg'][3] == pytest.approx(15)
    for row in rows:
        if 'step_mm' in row:
            assert np.count_nonzero(row['step_mm']) == 1
            assert np.max(np.abs(row['step_mm'])) <= 4
        if row['phase'] == 'approach':
            assert np.max(np.abs(row['error_mm'][1:])) <= 2


def test_single_axis_never_closes():
    result = simulate(-15, axis=1)
    assert result['phase'] == 'aligned'
    for row in result['trace']:
        assert row['gap_mm'] == 80
        if 'step_mm' in row:
            assert np.flatnonzero(row['step_mm']).tolist() == [1]


@pytest.mark.parametrize('fault,reason', [('depth', '深度不足'), ('stall', '未缩小'),
                                          ('empty', '间距'), ('slip', '滑动')])
def test_failed_grasp(fault, reason):
    result = simulate(-10, fault=fault)
    assert result['phase'] == 'stopped'
    assert reason in result['reason']


def test_fresh_frame_required_after_step():
    servo = BottleServo()
    sample = (100, {'error_mm': np.array([20., 5., 0.])}, np.eye(4), 80, 60)
    servo.update(*sample)
    with pytest.raises(ValueError, match='稳定腕帧'):
        servo.update(*sample)
    assert servo.phase == 'stopped'
