"""Provisional T(wrist_roll_link <- optical) matching the reviewed RViz sketch."""
import math
import numpy as np


def wrist_from_optical(distance=0.145, angle=math.radians(25)):
    c, s = math.cos(angle), math.sin(angle)
    t = np.eye(4)
    t[:3, 3] = distance * np.array([c, 0., -s])
    # +X right, +Y down, +Z forward; optical roll is assumed from the sketch.
    t[:3, 0] = [0., -1., 0.]
    t[:3, 2] = [-s, 0., -c]
    t[:3, 1] = np.cross(t[:3, 2], t[:3, 0])
    return t
