#!/usr/bin/env bash
set -eo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
if [[ ! -e /.dockerenv ]]; then
    mkdir -p .cache/servo
    exec docker run --rm --network none --user "$(id -u):$(id -g)" \
        -e PYTHONDONTWRITEBYTECODE=1 -w /workspace \
        -v "$PWD:/workspace:ro" -v "$PWD/.cache/servo:/workspace/.cache/servo" \
        --entrypoint bash lingxi-x2-ebv:latest scripts/sim_bottle_servo.sh "$@"
fi
source /opt/ros/humble/setup.bash
source aimdk/install/local_setup.bash
exec python3 src/x2_pick_place/tools/sim_bottle_servo.py "$@"
