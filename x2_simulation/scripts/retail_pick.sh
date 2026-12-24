#!/usr/bin/env bash
set -eo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
if [[ ! -e /.dockerenv ]]; then
    auth="${XAUTHORITY:-$HOME/.Xauthority}"
    exec docker run --rm --network none -e DISPLAY -e XAUTHORITY=/tmp/xauth \
        -e LIBGL_ALWAYS_SOFTWARE=1 -e MUJOCO_GL=glfw \
        -v /tmp/.X11-unix:/tmp/.X11-unix:ro -v "$auth:/tmp/xauth:ro" \
        -v "$PWD:/workspace" -w /workspace --entrypoint bash \
        lingxi-x2-ebv:latest scripts/retail_pick.sh "$@"
fi
source /opt/ros/humble/setup.bash
source /workspace/aimdk/install/local_setup.bash
export PYTHONPATH="/workspace/src/x2_pick_place:$PYTHONPATH"
exec python3 -m x2_pick_place.sim_pick --from-head --aimdk --viewer "$@"
