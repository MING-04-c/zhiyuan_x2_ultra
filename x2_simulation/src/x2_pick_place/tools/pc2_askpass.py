#!/usr/bin/env python3
"""OpenSSH password prompt for the verified PC2 camera connection."""

import os
import signal
import sys
import tkinter as tk
from tkinter import simpledialog


def close_preview(event):
    if "X2_PREVIEW_PID" in os.environ:
        os.kill(int(os.environ["X2_PREVIEW_PID"]), signal.SIGINT)
    return "break"


root = tk.Tk()
root.bind_all("<Control-c>", close_preview)
root.bind_all("<Control-C>", close_preview)
root.withdraw()
root.attributes("-topmost", True)
password = simpledialog.askstring(
    "X2 · 腕部摄像头登录",
    "请输入机器人 PC2 的 SSH 密码（agi@10.0.1.41）",
    show="*",
    parent=root,
)
root.destroy()
if password is None:
    sys.exit(1)
print(password)
