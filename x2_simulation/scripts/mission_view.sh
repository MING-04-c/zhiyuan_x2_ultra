#!/usr/bin/env bash
set -eo pipefail
if [[ ! -f /.dockerenv ]]; then
    echo '请在 x2-sim 容器中执行 /workspace/scripts/mission_view.sh' >&2
    exit 1
fi
cd /workspace
source /opt/ros/humble/setup.bash
source aimdk/install/local_setup.bash
export PYTHONPATH="/workspace/src/x2_ota_nav:/x2_data/mission-qt/usr/lib/python3/dist-packages:${PYTHONPATH:-}"
export PYTHONDONTWRITEBYTECODE=1
export ROS_DOMAIN_ID="${ROS_DOMAIN_ID:-0}" ROS_LOCALHOST_ONLY=0
exec python3 -m x2_ota_nav.mission_gui --db /x2_data/missions/library.sqlite "$@"
