#!/usr/bin/env python3
"""Course A entry point. Keep the flag across ROS environment re-exec."""
import os
from pathlib import Path
import sys

if __name__ == "__main__":
    launcher = Path(__file__).resolve().with_name("real_navigation.py")
    os.execv(sys.executable, [sys.executable, "-u", str(launcher), "--course-a", *sys.argv[1:]])
