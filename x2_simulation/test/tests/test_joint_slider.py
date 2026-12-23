"""Run in x2-sim with Tk and AimDK sourced. No ROS node or network traffic."""
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "src/x2_pick_place/x2_pick_place"))
import table_pose as pose


class Sliders(unittest.TestCase):
    def setUp(self):
        self.geo = pose.Geometry()
        self.q = self.geo.limits.mean(axis=1)
        self.fb = Mock()
        self.fb.read.side_effect = lambda: (pose.URS, 100, self.q.copy(), [.2, .3])
        self.fb.drive.side_effect = lambda: self.q[2:]
        self.fb.samples = {"arm": (0, pose.JointStateArray())}

    def test_start_gap(self):
        self.q[2] = np.deg2rad(38.95)
        self.fb.drive.side_effect = lambda: self.q[2:] + np.eye(14)[0] * np.deg2rad(3.97)
        with self.assertRaisesRegex(ValueError, r"left_shoulder_pitch_joint.*42.92.*38.95.*3.97"):
            pose.initial_offset(self.fb, self.q, pose.URS, self.geo)

    def test_stationary_window(self):
        window = pose.StaticWindow()
        drive = self.q[2:].copy()
        drive[0] += np.deg2rad(3.97)
        self.fb.drive.side_effect = lambda: drive
        def sample(t):
            for key in ("drive", "arm"):
                self.fb.samples[key] = (t, None)
            window.observe(self.fb, self.q)
        for t in range(22):
            sample(t * .05)
        window.validate(self.fb, self.q)
        self.q[3] += np.deg2rad(.2)
        sample(1.1)
        with self.assertRaisesRegex(ValueError, "仍在变化"):
            window.validate(self.fb, self.q)
        sample(1.5)
        with self.assertRaisesRegex(ValueError, "连续"):
            window.validate(self.fb, self.q)
        drive[0] += np.deg2rad(1)
        for t in range(22):
            sample(2 + t * .05)
        with self.assertRaisesRegex(ValueError, "4.5"):
            window.validate(self.fb, self.q)

    def test_pi_response(self):
        for sign in (-1, 1):
            start = self.q.copy()
            start[2] = np.deg2rad(38.95)
            target = start.copy()
            target[2] += np.deg2rad(sign * 2)
            bias = np.eye(16)[2] * np.deg2rad(3.97)
            pi = pose.PositionPI(2, start, target, bias, self.geo.limits)
            q = start.copy()
            drive = (start + bias)[2:]
            for frame in range(1, 161):
                t = .02 * frame
                u = min(t / 1.2, 1)
                desired = start + (target - start) * (3 - 2*u) * u**2
                out = pi.apply(t, 1.2, desired, q, drive)
                np.testing.assert_array_equal(out[3:], start[3:])
                self.assertLessEqual(abs(np.degrees(pi.trim)), .50001)
                drive = out[2:]
                # Synthetic plant with 85% incremental response and first-order lag.
                q += .3 * (start + .85 * (out - bias - start) - q)
                if t >= 1.6 and abs(np.degrees(target[2] - q[2])) < .15:
                    break
            self.assertLess(abs(np.degrees(target[2] - q[2])), .15)
            self.assertGreater(pi.trim * sign, 0)

    def test_pi_stall_and_timeout(self):
        goal = self.q + np.eye(16)[2] * np.deg2rad(1)
        pi = pose.PositionPI(2, self.q, goal, np.zeros(16), self.geo.limits)
        with self.assertRaisesRegex(ValueError, "未持续跟随"):
            for frame in range(1, 80):
                pi.apply(.02 * frame, 1.2, goal, self.q, goal[2:])
        self.assertEqual(pi.trim, 0)
        with self.assertRaisesRegex(ValueError, "更新间隔"):
            pi.apply(2, 1.2, goal, self.q, goal[2:])

    def test_shoulder_direction(self):
        self.q[2:9] = np.deg2rad([34.5, -1.8, 10.5, -66.6, .3, .1, .1])
        goal = self.q.copy()
        goal[2] += np.deg2rad(5)
        self.assertIn("X -35.4", pose.base_shift(self.geo, 0, self.q, goal))

    def test_stream_feedback_loss(self):
        node = Mock()
        pub = node.create_publisher.return_value
        node.count_publishers.return_value = 0
        pub.get_subscription_count.return_value = 1
        def read():
            if pub.publish.call_count >= 6:
                raise ValueError("模拟反馈中断")
            for key in ("arm", "drive"):
                self.fb.samples[key] = (pose.time.monotonic(), pose.JointStateArray())
            return pose.URS, 100, self.q.copy(), [.2, .3]
        self.fb.read.side_effect = read
        self.fb.drive.side_effect = lambda: self.q[2:] + np.eye(14)[0] * np.deg2rad(3.97)

        def loop(win):
            def walk(parent):
                for widget in parent.winfo_children():
                    yield widget
                    yield from walk(widget)
            widgets = list(walk(win))
            buttons = {w["text"]:w for w in widgets if isinstance(w, pose.tk.Button)}
            self.assertEqual(set(buttons), {"SD 站立", "URS 上肢控制", "停止发送", "清空输入", "开始持续发送"})
            field = next(w for w in widgets if isinstance(w, pose.tk.Entry))
            def start():
                field.insert(0, str(round(np.degrees(self.q[2]) + 1, 1)))
                buttons["开始持续发送"].invoke()
            win.after(1250, start)
            win.after(2050, win.quit)
            pose.tk.Misc.mainloop(win)
            for event in win.tk.call("after", "info"):
                win.after_cancel(event)
            win.destroy()
            self.assertEqual(pub.publish.call_count, 6)
            node.destroy_publisher.assert_called_once()

        with patch.object(pose, "rclpy", SimpleNamespace(ok=lambda: True, spin_once=Mock())), \
             patch.object(pose.tk.Tk, "mainloop", loop):
            pose.run(node, self.fb, self.geo, True, sliders=True)

    def test_visual_tolerance(self):
        start = self.q.copy()
        target = start + np.eye(16)[2] * np.deg2rad(2)
        actual = start + np.eye(16)[2] * np.deg2rad(1.71)
        self.assertTrue(pose.coarse_arrived(target, actual, 2, 1.71 / 2))
        self.assertFalse(pose.coarse_arrived(target, start, 2, 0))
        actual[3] += np.deg2rad(.7)
        self.assertFalse(pose.coarse_arrived(target, actual, 2, .855))
        with self.assertRaisesRegex(ValueError, "未跟随"):
            pose.coarse_check(start, target, start, target[2:], np.zeros(16), 2)

    def test_multiple_drafts(self):
        win = pose.tk.Tk()
        self.addCleanup(win.destroy)
        send = Mock()
        panel = pose.JointTargets(win, Mock(), self.geo, lambda: False, send)
        win.update()
        field = panel.entries[5]
        field.insert(0, "-89.2")
        field.focus_force()
        win.update()
        field.event_generate("<Return>")
        win.update()
        self.assertIs(win.focus_get(), panel.entries[6])
        panel.inputs[9].set("0")
        panel.inputs[2].set("16.5")
        for q in [self.q, None, self.q]:
            panel.update(q)
            for entry in panel.entries.values():
                entry.event_generate("<Motion>", x=2, y=3)
            win.update()
        send.assert_not_called()
        goal = panel.plan(self.q, self.q)
        np.testing.assert_allclose(np.degrees(goal[[5,9,2]]), [-89.2, 0, 16.5])
        self.assertEqual(field.get(), "-89.2")
        for invalid in ("12", "-136", "nan", "-20.23", "1e3", "inf"):
            panel.inputs[5].set(invalid)
            with self.assertRaises(ValueError):
                panel.plan(self.q, self.q)
            self.assertEqual(panel.inputs[2].get(), "16.5")
        panel.clear()
        with self.assertRaises(ValueError):
            panel.plan(self.q, self.q)
        for i in range(2, 16):
            panel.inputs[i].set("0")
        np.testing.assert_array_equal(panel.plan(self.q, self.q)[2:], 0)
        self.assertEqual(panel.count, 14)

    def test_speed(self):
        start = self.q.copy()
        goal = start.copy()
        goal[[2,9]] += np.deg2rad([10, -4])
        for peak, seconds in [(2.5, 6), (5, 3), (7.5, 2)]:
            self.assertAlmostEqual(pose.stream_duration(start, goal, peak), seconds)

    def test_continuous_absolute_target(self):
        node = Mock()
        pub = node.create_publisher.return_value
        node.count_publishers.return_value = 0
        pub.get_subscription_count.return_value = 1
        initial = self.q[2:].copy()
        initial[0] = np.deg2rad(25)
        self.q[2] = np.deg2rad(18)
        initial[3] += np.deg2rad(2)
        self.fb.drive.side_effect = lambda: initial.copy()
        def loop(win):
            def walk(parent):
                for widget in parent.winfo_children():
                    yield widget
                    yield from walk(widget)
            def wait(ms):
                win.after(ms, win.quit)
                pose.tk.Misc.mainloop(win)
            widgets = list(walk(win))
            buttons = {w["text"]: w for w in widgets if isinstance(w, pose.tk.Button)}
            self.assertFalse(any(isinstance(w, pose.tk.Scale) for w in widgets))
            try:
                win.update()
                self.assertNotIn("执行一步", buttons)
                fields = [w for w in widgets if isinstance(w, pose.tk.Entry)]
                self.assertEqual(len(fields), 14)
                fields[0].insert(0, "26")
                fields[10].insert(0, "-69.5")
                fields[1].insert(0, "250")
                buttons["开始持续发送"].invoke()
                node.create_publisher.assert_not_called()
                fields[1].delete(0, "end")
                win.update()
                node.create_publisher.assert_not_called()
                buttons["开始持续发送"].invoke()
                wait(3350)
                pub = node.create_publisher.return_value
                # The encoder stays 8 degrees short. Keep sending the absolute
                # endpoint until the operator stops the stream.
                sent = np.array([c.args[0].arm_pos for c in pub.publish.call_args_list])
                self.assertGreater(len(sent), 120)
                self.assertLess(sent[0, 0], np.deg2rad(25.1))
                self.assertTrue(np.all(np.diff(sent[:, 0]) >= 0))
                np.testing.assert_allclose(sent[-75:, 0], np.deg2rad(26))
                np.testing.assert_allclose(sent[-75:, 10], np.deg2rad(-69.5))
                a = (sent[:, 0] - initial[0]) / (np.deg2rad(26) - initial[0])
                b = (sent[:, 10] - initial[10]) / (np.deg2rad(-69.5) - initial[10])
                np.testing.assert_allclose(a, b, atol=1e-10)
                np.testing.assert_allclose(np.delete(sent - initial, [0,10], axis=1), 0, atol=1e-10)
                node.destroy_publisher.assert_not_called()
                buttons["停止发送"].invoke()
                wait(160)
                self.assertEqual(len(sent), pub.publish.call_count)
                self.assertEqual(fields[0].get(), "26")
                self.assertEqual(fields[10].get(), "-69.5")
                node.destroy_publisher.assert_called_once()
            finally:
                for event in win.tk.call("after", "info"):
                    win.after_cancel(event)
                win.destroy()

        with patch.object(pose, "rclpy", SimpleNamespace(ok=lambda: True, spin_once=Mock())), \
             patch.object(pose.tk.Tk, "mainloop", loop):
            pose.run(node, self.fb, self.geo, True, sliders=True)

if __name__ == "__main__":
    unittest.main()
