import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'src/x2_pick_place/tools'))
from head_health import HeadHealth


class HeadHealthTest(unittest.TestCase):
    def test_loss_and_recovery_between_polls(self):
        now = [0.]
        health = HeadHealth(clock=lambda: now[0])
        self.assertIsNone(health.token())
        health.update((10, 11))
        token = health.token()
        now[0] = 4
        health.update((20, 21))
        self.assertNotEqual(health.token(), token)
        self.assertIsNotNone(health.token())

    def test_repeat_one_eye_does_not_prolong_health(self):
        now = [0.]
        health = HeadHealth(clock=lambda: now[0])
        health.update((10, 11))
        now[0] = 2.9
        self.assertFalse(health.update((10, 12)))
        now[0] = 3.
        self.assertIsNone(health.token())

    def test_process_exit_invalidates_selections(self):
        health = HeadHealth()
        health.update((10, 11))
        token = health.token()
        health.disconnect()
        self.assertIsNone(health.token())
        health.update((1, 2))
        self.assertNotEqual(health.token(), token)
