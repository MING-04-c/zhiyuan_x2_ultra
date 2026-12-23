"""Replay AimDK's automatic standing/walking transitions without a ROS node."""
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "src/x2_pick_place/tools"))
from align_base import Base, McInputAction, SD, SOURCE, URS, WALK


class AlignmentReplay(unittest.TestCase):
    def setUp(self):
        self.clock = 0.
        self.mode = SD
        self.status = 100
        self.active = SimpleNamespace(name="", timeout=1000)
        self.speed_status = SimpleNamespace(
            speed_mode=SimpleNamespace(value=1),
            forward_bounds=SimpleNamespace(min_value=-1., max_value=.8),
            lateral_bounds=SimpleNamespace(min_value=-1., max_value=1.))
        self.pose = np.eye(4)
        self.commands = []
        self.follow = True
        self.auto_stand = True
        self.released = None
        self.request = dict(odom_frame="test", odom_from_torso=np.eye(4), stamp_ns=1,
                            target=[.53, .19, .3], side="left", scene_m=np.ones((100, 3)))
        base = self.base = Base.__new__(Base)
        base.node = Mock()
        base.node.count_publishers.return_value = 0
        base.node.create_publisher.return_value.get_subscription_count.return_value = 2
        base.rc_last = base.rc_zero_since = None
        base.acquired_source = False
        base.publisher = None
        base.odom = (0, 1, None)
        base.pose = self.pose.copy
        base.ankle_positions = lambda pose: np.tile(pose[:3, 3], (2, 1))
        base.feedback = SimpleNamespace(
            read=lambda: (self.mode, self.status), qos=None,
            samples={"mc": (0, SimpleNamespace(input_source=self.active, speed_status=self.speed_status))})
        base.spin = self.spin
        base.source = Mock(side_effect=self.source)
        base.velocity = self.velocity
        base.switch = Mock(side_effect=self.switch)
        clock = patch("align_base.time")
        timer = clock.start()
        self.addCleanup(clock.stop)
        timer.monotonic.side_effect = lambda: self.clock

    def spin(self):
        self.clock += .02
        if self.status == 200:
            self.mode, self.status = WALK, 100
        if self.mode == WALK and self.auto_stand and self.released and self.clock - self.released > 2:
            self.mode = SD

    def source(self, action):
        if action == McInputAction.INPUTACTION_DELETE:
            self.released = self.clock
            self.active.name = ""

    def velocity(self, axis=0, speed=0.):
        self.commands.append((axis, speed))
        self.active.name = SOURCE
        if self.follow and speed:
            if self.mode == SD:
                self.mode = WALK
                self.status = 200
            self.pose[axis, 3] += speed * .02

    def switch(self, target):
        self.assertEqual(self.mode, SD)
        self.assertIn(target, (SD, URS))
        self.mode = target

    def test_standing_start_and_automatic_return(self):
        result = self.base.run(self.request)
        np.testing.assert_allclose(result["base_measured_m"], [.03, -.03], atol=.008)
        self.assertEqual(self.mode, URS)
        self.assertGreater(self.clock - self.released, 2.5)
        moving = [v for _, v in self.commands if v]
        self.assertAlmostEqual(moving[0], -.06)
        self.assertIn((1, -.80), self.commands)
        self.assertLessEqual(max(abs(v) for axis, v in self.commands if axis == 0), .08)
        self.assertEqual(self.commands[-1][1], 0)

    def test_live_directional_bounds(self):
        self.speed_status.lateral_bounds.min_value = -.025
        self.speed_status.forward_bounds.max_value = .022
        self.assertEqual(self.base.axis_speed(1, -1, .045), -.025)
        self.assertEqual(self.base.axis_speed(0, 1, .045), .022)
        self.assertEqual(self.base.axis_speed(1, 1, .045), .08)
        self.assertEqual(self.base.axis_speed(1, 1, .012, following=True), .80)
        self.assertEqual(self.base.axis_speed(1, -1, .012, following=True), -.025)
        self.assertEqual(self.base.axis_speed(1, -1, .045, starting=True), -.025)
        self.assertEqual(self.base.axis_speed(0, -1, .045, starting=True), -.10)
        self.speed_status.lateral_bounds.min_value = 0.
        with self.assertRaisesRegex(ValueError, "不允许该方向"):
            self.base.run(self.request)
        self.assertFalse(any(speed for _, speed in self.commands))
        self.assertIsNotNone(self.released)

    def test_below_start_threshold(self):
        self.follow = False
        with self.assertRaisesRegex(ValueError, "左右对位未跟随.*实测.*下发峰值 0.8 m/s.*STAND_DEFAULT.*起步发出 [0-9]+ 帧.*观察到行走 False.*停稳后"):
            self.base.run(self.request)
        self.assertIsNotNone(self.released)
        self.assertEqual(self.commands[-1][1], 0)

        starts = [v for _, v in self.commands if v]
        self.assertAlmostEqual(starts[0], -.06)
        self.assertGreaterEqual(len(starts), 495)
        self.assertLessEqual(len(starts), 501)
        self.assertTrue(all(v == -.80 for v in starts[1:]))

    def test_delayed_walk_acknowledgement(self):
        self.follow = False
        def delayed_start():
            self.spin()
            if self.mode == SD and not self.released and self.commands[-8:] == [(1, -.80)] * 8:
                self.mode = WALK
                self.follow = True

        self.base.spin = delayed_start
        with patch.object(self.base, "axis_speed", wraps=self.base.axis_speed) as requests:
            self.base.run(self.request)
        self.assertEqual(self.mode, URS)
        self.assertEqual(sum(call.kwargs.get("starting", False) for call in requests.call_args_list), 8)

    def test_missing_initial_feedback_never_sends(self):
        self.base.feedback.read = Mock(side_effect=ValueError("等待新鲜反馈 arm"))
        with self.assertRaisesRegex(ValueError, "起始位姿未就绪.*arm"):
            self.base.run(self.request)
        self.assertFalse(self.commands)
        self.base.source.assert_not_called()

    def test_no_velocity_subscriber(self):
        self.base.node.create_publisher.return_value.get_subscription_count.return_value = 1
        with self.assertRaisesRegex(ValueError, "未发送起步指令"):
            self.base.run(self.request)
        self.assertFalse(self.commands)
        self.assertIsNotNone(self.released)

    def test_latched_rc_after_timeout_and_manual_takeover(self):
        self.active.name = "rc"
        msg = SimpleNamespace(source="rc", forward_velocity=0., lateral_velocity=0., angular_velocity=0.)
        for _ in range(55):
            self.base.observe_rc(msg)
            self.clock += .02
        self.assertEqual(self.base.drive_state(), (SD, 100))
        msg.angular_velocity = .1
        self.base.observe_rc(msg)
        with self.assertRaisesRegex(ValueError, "rc"):
            self.base.drive_state()
        self.active.name = SOURCE
        self.base.drive_state()
        self.active.name = "rc"
        msg.angular_velocity = 0.
        for _ in range(55):
            self.base.observe_rc(msg)
            self.clock += .02
        with self.assertRaisesRegex(ValueError, "rc"):
            self.base.drive_state()

    def test_torso_shift_with_stationary_feet_stops_before_forward_segment(self):
        self.base.ankle_positions = lambda pose: np.zeros((2, 3))
        with self.assertRaisesRegex(ValueError, "左右段双踝未确认到位.*双踝中点"):
            self.base.run(self.request)
        self.assertFalse(any(axis == 0 and speed for axis, speed in self.commands))
        self.assertIsNotNone(self.released)
        self.assertEqual(self.commands[-1][1], 0)

    def test_other_source(self):
        self.active.name = "rc"
        with self.assertRaisesRegex(ValueError, "rc"):
            self.base.run(self.request)
        self.base.source.assert_not_called()
        self.assertFalse(self.commands)

    def test_controller_takeover_stops_motion(self):
        def takeover():
            self.spin()
            if self.commands:
                self.active.name = "rc"

        self.base.spin = takeover
        with self.assertRaisesRegex(ValueError, "rc"):
            self.base.run(self.request)
        self.assertEqual(sum(speed != 0 for _, speed in self.commands), 1)
        self.assertIsNotNone(self.released)
        self.assertEqual(self.commands[-1][1], 0)

    def test_axis_limits_allow_60_mm_deviation_and_30_mm_overshoot(self):
        def transient_offset():
            self.spin()
            if len(self.commands) == 1:
                self.pose[:2, 3] = [.060, -.060]
            elif len(self.commands) == 2:
                self.pose[:2, 3] = [0., -.030]

        self.base.spin = transient_offset
        self.base.run(self.request)
        self.assertEqual(self.mode, URS)

    def test_initial_reverse_excursion_ends_boost_and_allows_recovery(self):
        self.follow = False
        def simulate_load_transfer():
            self.spin()
            if not self.follow and self.commands and self.commands[-1] == (1, -.80):
                self.pose[1, 3] = .0118
                self.follow = True

        self.base.spin = simulate_load_transfer
        with patch.object(self.base, "axis_speed", wraps=self.base.axis_speed) as requests:
            self.base.run(self.request)
        self.assertEqual(self.mode, URS)
        self.assertEqual(sum(call.kwargs.get("starting", False) for call in requests.call_args_list), 1)
        self.assertLess(self.pose[1, 3], 0)

    def test_axis_deviation_stops_before_next_axis_and_reports_recovery(self):
        def sway():
            self.spin()
            if self.commands:
                self.pose[0, 3] = .0601 if self.released is None else .003

        self.base.spin = sway
        with self.assertRaisesRegex(ValueError, r"左右段偏离轴线 60\.1 mm（限 60）.*触发时 前 \+60\.1.*停稳后 前 \+3\.0"):
            self.base.run(self.request)
        self.assertEqual(sum(speed != 0 for _, speed in self.commands), 1)
        self.assertEqual(self.commands[-1][1], 0)
        self.assertIsNotNone(self.released)
        self.base.switch.assert_called_once_with(SD)

    def test_overshoot_preserved_if_standing_times_out(self):
        def overshoot():
            self.spin()
            if self.commands:
                self.pose[1, 3] = -.0601

        self.base.spin = overshoot
        self.auto_stand = False
        with self.assertRaisesRegex(ValueError, r"左右段越过目标 30\.1 mm（限 30）.*左 -60\.1.*停稳检查失败"):
            self.base.run(self.request)
        self.assertIsNotNone(self.released)
        self.assertEqual(self.commands[-1][1], 0)

    def test_no_return_to_standing(self):
        self.auto_stand = False
        with self.assertRaisesRegex(ValueError, "未确认恢复稳定站立"):
            self.base.run(self.request)
        self.assertEqual(self.mode, WALK)
        self.assertIsNotNone(self.released)
