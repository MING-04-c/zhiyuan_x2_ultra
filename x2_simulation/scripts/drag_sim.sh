#!/usr/bin/env bash
set -eu
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
if [[ ! -e /.dockerenv ]]; then
    exec docker exec -i -w /workspace x2-sim ./scripts/drag_sim.sh "$@"
fi
exec python3 src/x2_pick_place/x2_pick_place/drag_sim.py "$@"
