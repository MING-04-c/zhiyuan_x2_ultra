#!/usr/bin/env bash
#cd /workspace
#./scripts/connect_x2.sh
set -euo pipefail

# Explicit destination works both on the host and inside x2-sim.
address=10.0.1.40
case "${1:-}" in
    --check)
        exec python3 - "$address" <<'PY'
import socket
import sys

address = sys.argv[1]
try:
    with socket.create_connection((address, 22), timeout=5) as connection:
        with connection.makefile('rb') as stream:
            banner = stream.readline(256)
        if not banner.startswith(b'SSH-'):
            sys.exit('端口已响应，但未收到 SSH 标识。')
except OSError as error:
    sys.exit(f'{address}:22 未收到 SSH 响应 ({error})，请检查机器人网线、网卡地址和代理路由。')
print(f'{address}:22 SSH 服务可达，尚未验证登录。')
PY
        ;;
    '') exec ssh -o ConnectTimeout=6 -p 22 "agi@$address" ;;
    *) echo "用法: $0 [--check]" >&2; exit 2 ;;
esac
