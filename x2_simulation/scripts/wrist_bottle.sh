#!/usr/bin/env bash
set -eo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
if [[ ! -e /.dockerenv ]]; then
    auth_args=()
    auth=${XAUTHORITY:-$HOME/.Xauthority}
    if [[ -f "$auth" ]]; then
        auth_args=(-e XAUTHORITY=/tmp/xauth -v "$auth:/tmp/xauth:ro")
    fi
    exec docker run --rm -i --network host --ipc host -e DISPLAY -e ROS_DOMAIN_ID \
        -v /tmp/.X11-unix:/tmp/.X11-unix:ro "${auth_args[@]}" \
        -v "$PWD:/workspace" -w /workspace --entrypoint bash lingxi-x2-ebv:latest scripts/wrist_bottle.sh "$@"
fi
source /opt/ros/humble/setup.bash
source aimdk/install/local_setup.bash
tk_lib="$PWD/.cache/preview-tk/usr/lib"
export LD_LIBRARY_PATH="$tk_lib:$LD_LIBRARY_PATH"
export PYTHONPATH="$tk_lib/python3.10:$tk_lib/python3.10/lib-dynload:$PWD/.cache/preview-py310:$PWD/src/x2_pick_place:$PWD/src/x2_wrist_cameras:$PYTHONPATH"
export OPENBLAS_NUM_THREADS=1
if [[ -d .cache/preview-fonts ]]; then
    mkdir -p "$HOME/.local/share/fonts"
    ln -sfn "$PWD/.cache/preview-fonts" "$HOME/.local/share/fonts/x2-preview"
fi
exec python3 src/x2_pick_place/tools/wrist_bottle.py "$@"
