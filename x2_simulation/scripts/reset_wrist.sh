#!/usr/bin/env bash
set -euo pipefail
mode=${1:---reset}
if [[ $# -gt 1 || ( $mode != --reset && $mode != --check ) ]]; then
    echo '用法: ./scripts/reset_wrist.sh [--check|--reset]' >&2
    exit 2
fi

# Use a terminal for sudo, keeping the remote script separate from password input.
remote=$(cat <<'REMOTE'
set -euo pipefail
port=/sys/bus/usb/devices/1-3.2
check_device() {
    if [[ ! -d $port || $(cat "$port/idVendor") != 8086 || $(cat "$port/idProduct") != 0b5b ]]; then
        echo '端口 1-3.2 上没有预期的 D405，请检查接线和 USB 拓扑。' >&2
        exit 1
    fi
    serial=$(cat "$port/serial" 2>/dev/null || true)
    printf -v address '%03d/%03d' "$(cat "$port/busnum")" "$(cat "$port/devnum")"
    echo "PC2 D405 USB $address 序列号 ${serial:-缺失}"
    if [[ -n $serial && $serial != 412622271105 ]]; then
        echo '序列号与右腕不符，退出。' >&2
        exit 1
    fi
    if [[ -z $serial ]]; then
        grep -qsx 243223071283 /sys/bus/usb/devices/*/serial || {
            echo '无法确认另一台左腕相机，退出。' >&2
            exit 1
        }
    fi
}
check_device
if [[ $1 == --reset ]]; then
    if [[ -n $serial ]]; then
        echo '右腕序列号已正常，跳过复位，仅验证出图。'
    else
        sudo -v
        check_device
        [[ -z $serial ]] || exit 1
        sudo -n /usr/bin/usbreset "$address"
        sleep 2
        udevadm settle --timeout=8
        check_device
    fi
fi
timeout 15 python3 - "$port" <<'PY'
from pathlib import Path
import sys
import cv2

port = Path(sys.argv[1]).resolve()
devices = [p.resolve() for p in Path('/dev/v4l/by-id').glob('*405*video-index4')
           if port in (Path('/sys/class/video4linux') / p.resolve().name).resolve().parents]
if len(devices) != 1:
    sys.exit('该端口找不到唯一的 D405 彩色节点')
camera = cv2.VideoCapture(str(devices[0]), cv2.CAP_V4L2)
try:
    camera.set(cv2.CAP_PROP_FOURCC, cv2.VideoWriter_fourcc(*'YUYV'))
    camera.set(cv2.CAP_PROP_FRAME_WIDTH, 640)
    camera.set(cv2.CAP_PROP_FRAME_HEIGHT, 480)
    camera.set(cv2.CAP_PROP_FPS, 15)
    for _ in range(3):
        ok, frame = camera.read()
        if not ok or frame.shape != (480, 640, 3):
            sys.exit('读帧失败，请检查相机占用和连接')
    print(f'{devices[0]} RGB 640×480 连续三帧正常')
finally:
    camera.release()
PY
if [[ -z $serial ]]; then
    echo '序列号仍缺失，按序列号启动的预览仍可能失败。'
    exit 3
fi
REMOTE
)
known_hosts="$(dirname -- "${BASH_SOURCE[0]}")/../.cache/pc2_known_hosts"
options=(-o ConnectTimeout=6)
if [[ -s $known_hosts ]]; then
    options+=(-o "UserKnownHostsFile=$known_hosts" -o StrictHostKeyChecking=yes)
fi
# Quote for the remote login shell.
command=$(python3 -c 'import shlex, sys; print(shlex.join(sys.argv[1:]))' bash -c "$remote" wrist "$mode")
exec ssh -tt "${options[@]}" agi@10.0.1.41 "$command"
