"""Regression checks for image/TF frame conventions and read-only grasp geometry."""

import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "src/x2_pick_place/tools"))
from grasp_geometry import candidate, register
from grasp_preview import example, validated


class GraspTest(unittest.TestCase):
    def test_registration_uses_depth_to_color_transform_and_nearest_z(self):
        k = np.array([[100.0, 0, 4], [0, 100.0, 3], [0, 0, 1]])
        z = np.zeros((7, 10), np.float32)
        z[3, 2], z[3, 3] = 0.5, 1
        t = np.eye(4)
        t[0, 3] = 0.01
        _, aligned = register(np.zeros((7, 10, 3), np.uint8), z, k, None, k, None, t)
        self.assertEqual(aligned[3, 4], 0.5)
        self.assertEqual(np.isfinite(aligned).sum(), 1)

    def test_pose_of_slanted_face(self):
        frame, instances = example()
        data = validated(frame)
        pose = candidate(instances[0][2], data["depth_m"], data["K"], 40)
        n = np.array([-0.38, 0, 1])
        n /= np.linalg.norm(n)
        np.testing.assert_allclose(pose["approach"], n, atol=1e-5)
        np.testing.assert_allclose(
            pose["center"] - pose["surface"], n * 0.020, atol=1e-6
        )
        self.assertAlmostEqual(pose["closing"] @ n, 0, places=5)

    def test_invalid_frames_and_depth(self):
        data, objects = example()
        with self.assertRaisesRegex(ValueError, "20 ms"):
            validated(dict(data, depth_ns=data["rgb_ns"] + 20_000_001))
        with self.assertRaisesRegex(ValueError, "刚体变换"):
            validated(dict(data, torso_from_camera=np.zeros((4, 4))))
        with self.assertRaisesRegex(ValueError, "有效深度"):
            candidate(objects[0][2], data["depth_m"] * np.nan, data["K"], 40)
