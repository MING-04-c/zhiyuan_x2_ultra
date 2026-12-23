#!/usr/bin/env bash
set -eo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
if [[ ! -e /.dockerenv ]]; then
    exec docker exec -w /workspace x2-sim ./scripts/review_mcap.sh "$@"
fi
source /opt/ros/humble/setup.bash
source aimdk/install/local_setup.bash
set -u
mcap_prefix="$PWD/.cache/mcap-humble/opt/ros/humble"
if [[ -f "$mcap_prefix/lib/librosbag2_storage_mcap.so" ]] && ! ros2 pkg prefix rosbag2_storage_mcap >/dev/null 2>&1; then
    export AMENT_PREFIX_PATH="$mcap_prefix:${AMENT_PREFIX_PATH:-}"
    export LD_LIBRARY_PATH="$mcap_prefix/lib:${LD_LIBRARY_PATH:-}"
fi
if ! python3 -c 'import tkinter' 2>/dev/null; then
    tk_lib="$PWD/.cache/preview-tk/usr/lib"
    export LD_LIBRARY_PATH="$tk_lib:${LD_LIBRARY_PATH:-}"
    export PYTHONPATH="$tk_lib/python3.10:$tk_lib/python3.10/lib-dynload:${PYTHONPATH:-}"
    if [[ -d .cache/preview-fonts ]]; then
        mkdir -p "$HOME/.local/share/fonts"
        ln -sfn "$PWD/.cache/preview-fonts" "$HOME/.local/share/fonts/x2-preview"
    fi
fi
export PYTHONPATH="$PWD/src/x2_data_capture:${PYTHONPATH:-}"
exec python3 -m x2_data_capture.playback "$@"
