#!/usr/bin/env bash
set -eo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
if [[ ! -e /.dockerenv ]]; then
    exec docker exec -i -w /workspace x2-sim bash scripts/collect_wrist.sh "$@"
fi
source /opt/ros/humble/setup.bash
source aimdk/install/local_setup.bash
export ROS_DOMAIN_ID="${ROS_DOMAIN_ID:-0}" ROS_LOCALHOST_ONLY="${ROS_LOCALHOST_ONLY:-0}"
export PYTHONPATH="$PWD/src/x2_pick_place:$PYTHONPATH"
if ! python3 -c 'import tkinter' 2>/dev/null; then
    tk_lib="$PWD/.cache/preview-tk/usr/lib"
    export LD_LIBRARY_PATH="$tk_lib:$LD_LIBRARY_PATH"
    export PYTHONPATH="$tk_lib/python3.10:$tk_lib/python3.10/lib-dynload:$PYTHONPATH"
fi
exec python3 src/x2_pick_place/tools/collect_wrist.py "$@"
