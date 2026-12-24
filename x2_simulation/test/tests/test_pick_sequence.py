"""Replay the localization stages without publishing ROS commands."""
import base64
import sys
import time
import unittest
from pathlib import Path

import cv2
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "src/x2_pick_place/tools"))
from pick_sequence import decode_metric, sequence, wrist_sample


class Replay(unittest.TestCase):
    def setUp(self):
        self.mask = np.ones((31, 31), np.uint8)
        self.image = np.zeros((31, 31, 3), np.uint8)
        self.head = dict(odom_frame="leg_odom", odom_from_torso=np.eye(4),
                         torso_from_camera=np.eye(4), torso_from_right_wrist=np.eye(4),
                         depth_m=np.full((31,31), .4), bgr=self.image, rgb_ns=10,
                         K=np.array([[100,0,15],[0,100,15],[0,0,1]], dtype=float))
        self.fresh = dict(self.head, rgb_ns=20, odom_from_torso=np.eye(4))
        self.fresh["odom_from_torso"][0,3] = .025
        self.items = [("snack", .9, self.mask)]
        self.xyz = np.zeros(self.image.shape, np.float32)
        self.xyz[:] = [.025, 0, .401]
        self.calls = []

    def sample(self, side, frame):
        self.calls.append(side)
        return (dict(image=self.image, xyz=self.xyz, stamp_ns=30, clock_error_ns=1000,
                     skew_ms=.1, serial="right", k=[100,0,15,0,100,15,0,0,1]),
                np.eye(4), np.eye(4), "test")

    def run_flow(self, sample=None):
        def run(script, request, flags):
            self.calls.append(script)
            return dict(status="arrived")
        return sequence(self.head, dict(side="right", target=[.025,0,.4]), "snack",
                        lambda image:self.items, lambda:self.fresh, run, sample or self.sample,
                        lambda:None, lambda *_:None)

    def test_order_and_coordinates(self):
        result, image = self.run_flow()
        self.assertEqual(self.calls, ["right","align_base.py","plan_wrist_observation.py","right"])
        self.assertEqual(result["status"], "localized")
        np.testing.assert_allclose(result["correction_m"], [0,0,.001], atol=1e-6)
        grasp = result["grasp_candidate"]
        self.assertEqual(grasp["frame"], "torso_link")
        np.testing.assert_allclose(grasp["contact_surface_m"], [.025,0,.401], atol=1e-6)
        self.assertAlmostEqual(np.linalg.norm(grasp["approach_m"]), 1)
        self.assertAlmostEqual(np.linalg.norm(grasp["closing_axis"]), 1)
        self.assertAlmostEqual(np.dot(grasp["approach_m"], grasp["closing_axis"]), 0, places=6)
        self.assertTrue(image.any())

    def test_rgb_only_full_sequence(self):
        packets = []
        def fresh_rgb(side, frame_id):
            self.calls.append(side)
            frame = dict(image=self.image, serial="right", generation="old")
            def refresh(serial, token):
                self.assertEqual(serial, "right")
                packets.append(token)
                frame["generation"] = token
            frame["refresh"] = refresh
            return wrist_sample(lambda _: frame, side, frame_id, lambda: None)
        result, image = self.run_flow(fresh_rgb)
        self.assertEqual(self.calls, ["right","align_base.py","plan_wrist_observation.py","right"])
        self.assertEqual(len(set(packets)), 2)
        self.assertEqual(result["wrist_generation"], packets[-1])
        self.assertEqual(result["status"], "wrist_rgb_review")
        self.assertTrue(image.any())
        self.assertEqual(result["wrist_scores"], [.9])
        self.assertNotIn("torso_xyz_m", result)

    def test_missing_wrist_prevents_motion(self):
        def missing(*_):
            raise ValueError("无腕帧")
        with self.assertRaisesRegex(ValueError,"无腕帧"):
            self.run_flow(missing)
        self.assertFalse(self.calls)

    def test_ambiguous_recapture_stops_before_arm(self):
        self.items *= 2
        with self.assertRaisesRegex(ValueError,"2 个"):
            self.run_flow()
        self.assertNotIn("plan_wrist_observation.py", self.calls)

    def test_stale_recapture(self):
        self.fresh["rgb_ns"] = 9
        with self.assertRaisesRegex(ValueError,"复拍时间"):
            self.run_flow()

    def test_invalid_wrist_depth(self):
        self.xyz[:] = np.nan
        with self.assertRaisesRegex(ValueError,"0 个"):
            self.run_flow()

    def test_xyz_not_flipped_and_stale_clock(self):
        packed = np.zeros_like(self.image, dtype=np.uint16)
        packed[:10,:10] = [32758,32788,33168]
        encoded = cv2.imencode(".png", packed)[1]
        item = dict(xyz_png=base64.b64encode(encoded), skew_ms=1,
                    captured_ns=10, serial="right", global_time=True)
        metric = decode_metric(item, self.image, (time.monotonic(),100,4))
        np.testing.assert_allclose(metric["xyz"][0,0], [-.01,.02,.4], atol=1e-6)
        self.assertTrue(np.isnan(metric["xyz"][-1,-1]).all())
        self.assertEqual(metric["stamp_ns"], 110)
        with self.assertRaisesRegex(ValueError,"PC2"):
            decode_metric(item, self.image, (time.monotonic()-13,100,4))
