"""Observation arm stream follows its time profile across a steady joint error."""
from pathlib import Path
import sys
from types import SimpleNamespace
from unittest.mock import Mock, patch

import numpy as np
from builtin_interfaces.msg import Time

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "src/x2_pick_place/tools"))
import plan_wrist_observation as observation


def test_observation_stream_ignores_steady_tracking_error():
    start = np.zeros(16)
    goal = start.copy()
    goal[9] = .2
    feedback = Mock()
    feedback.qos = None
    feedback.samples = {"arm": (0, SimpleNamespace(header=SimpleNamespace(stamp=Time())))}
    reads = 0

    def read():
        nonlocal reads
        reads += 1
        actual = start.copy() if reads == 1 else goal.copy()
        if reads > 1:
            actual[9] -= np.deg2rad(3.47)
        return observation.URS, 100, actual, [0., 0.]

    feedback.read.side_effect = read
    feedback.drive.return_value = start[2:]
    publisher = Mock()
    publisher.get_subscription_count.return_value = 1
    node = Mock()
    node.create_publisher.return_value = publisher
    node.count_publishers.return_value = 0
    clock_value = 0.

    def monotonic():
        nonlocal clock_value
        clock_value += .02
        return clock_value

    expected = np.array([.1, .2, .3])
    with patch.object(observation.rclpy, "ok", side_effect=[True] * 200), \
         patch.object(observation.rclpy, "spin_once"), \
         patch.object(observation.time, "monotonic", side_effect=monotonic), \
         patch.object(observation.time, "sleep"), \
         patch.object(observation, "in_camera", return_value=expected):
        result = observation.stream(
            node, feedback, SimpleNamespace(limits=np.tile([-2., 2.], (16, 1))),
            start, [goal], [.3], [0., 0.], np.zeros(16), 1,
            np.zeros(3), np.eye(4), expected,
        )
    assert result["status"] == "arrived"
    assert result["sent"] > 10
    assert publisher.publish.call_count == result["sent"]
