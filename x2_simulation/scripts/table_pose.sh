#!/usr/bin/env bash
set -eo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
if [[ ! -e /.dockerenv ]]; then
    exec docker exec -i -w /workspace x2-sim ./scripts/table_pose.sh "$@"
fi
source /opt/ros/humble/setup.bash
source aimdk/install/local_setup.bash
export ROS_DOMAIN_ID=0 ROS_LOCALHOST_ONLY=0
if ! python3 -c 'import tkinter' 2>/dev/null; then
    tk_lib="$PWD/.cache/preview-tk/usr/lib"
    export LD_LIBRARY_PATH="$tk_lib:${LD_LIBRARY_PATH:-}"
    export PYTHONPATH="$tk_lib/python3.10:$tk_lib/python3.10/lib-dynload:$PYTHONPATH"
fi
# Existing containers may predate the image's fonts-noto-cjk package.
if [[ -f "$PWD/.cache/preview-fonts/NotoSansCJK-Regular.ttc" ]]; then
    fonts="${XDG_DATA_HOME:-$HOME/.local/share}/fonts"
    mkdir -p "$fonts"
    if [[ ! -e "$fonts/x2-preview" ]]; then
        ln -sfn "$PWD/.cache/preview-fonts" "$fonts/x2-preview"
    fi
fi
exec python3 src/x2_pick_place/x2_pick_place/table_pose.py "$@"
