#!/usr/bin/env bash
set -eu
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
exec ./scripts/table_pose.sh --sliders "$@"
