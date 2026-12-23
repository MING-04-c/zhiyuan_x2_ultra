#!/usr/bin/env bash
set -Eeuo pipefail

if [[ ! -e /.dockerenv ]]; then
    printf '%s\n' '请先用 ./run_docker.sh 启动 x2-sim，再在容器终端运行此脚本。' >&2
    exit 1
fi

workspace=/workspace
cd "$workspace"
export ROS_DOMAIN_ID="${ROS_DOMAIN_ID:-0}"
export ROS_LOCALHOST_ONLY=0
export RMW_IMPLEMENTATION="${RMW_IMPLEMENTATION:-rmw_fastrtps_cpp}"
# ROS setup files read optional variables that may be unset.
set +u
source /opt/ros/humble/setup.bash
source "$workspace/aimdk/install/local_setup.bash"
set -u

if ! ros2 pkg prefix x2_data_capture >/dev/null 2>&1; then
    colcon build --base-paths src --packages-select x2_data_capture
fi
set +u
source "$workspace/install/local_setup.bash"
set -u

mcap_prefix="$workspace/.cache/mcap-humble/opt/ros/humble"
if [[ -f "$mcap_prefix/lib/librosbag2_storage_mcap.so" ]] && ! ros2 pkg prefix rosbag2_storage_mcap >/dev/null 2>&1; then
    export AMENT_PREFIX_PATH="$mcap_prefix:${AMENT_PREFIX_PATH:-}"
    export LD_LIBRARY_PATH="$mcap_prefix/lib:${LD_LIBRARY_PATH:-}"
fi
bag_help=$(ros2 bag record --help 2>&1)
if ! grep -Fq -- 'mcap' <<<"$bag_help"; then
    printf '%s\n' '缺少 MCAP 插件，可继续预览。需要录制时请在容器内安装插件并重新打开界面。' >&2
    printf '%s\n' 'apt-get update && apt-get install -y ros-humble-rosbag2-storage-mcap' >&2
    export X2_MCAP_UNAVAILABLE=1
fi

review_pid=''
preview_pid=''
cleanup() {
    local pid
    for pid in "$preview_pid" "$review_pid"; do
        if [[ -n $pid ]] && kill -0 "$pid" 2>/dev/null; then
            if [[ $pid == "$review_pid" ]]; then
                kill -INT "$pid" 2>/dev/null || true
            else
                kill -TERM "$pid" 2>/dev/null || true
            fi
        fi
    done
    for pid in "$preview_pid" "$review_pid"; do
        if [[ -n $pid ]]; then
            wait "$pid" 2>/dev/null || true
        fi
    done
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

printf '%s\n' '正在启动 RViz 和相机预览。连接机器人后，在相机窗口填写 episode 名和保存目录，再按“开始录制”。'
ros2 launch x2_data_capture review.launch.py &
review_pid=$!
sleep 3
./scripts/preview_snacks.sh --wrist-source auto &
preview_pid=$!

wait -n "$review_pid" "$preview_pid"
