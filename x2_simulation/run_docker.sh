#!/usr/bin/env bash
set -euo pipefail

workspace=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
image=${X2_SIM_IMAGE:-lingxi-x2-ebv:latest}
data_dir=${X2_DATA_DIR:-"$workspace/../../x2_data"}

if ! command -v docker >/dev/null 2>&1; then
    printf '%s\n' '找不到 Docker 命令。若当前在容器内，请先输入 exit，再从宿主机终端运行此脚本。' >&2
    exit 1
fi

for launcher in sim_mujoco/bin/start_sim.sh mc/bin/em_run.sh; do
    if [[ ! -x "$workspace/$launcher" ]]; then
        printf '找不到可执行的仿真脚本 %s\n' "$workspace/$launcher" >&2
        exit 1
    fi
done

if ! docker image inspect "$image" >/dev/null 2>&1; then
    printf '无法访问本地镜像 %s，请确认 Docker 可用并已构建镜像。\n' "$image" >&2
    if [[ "$image" == lingxi-x2-ebv:latest ]]; then
        printf 'docker build -t %s %q\n' "$image" "$workspace" >&2
    fi
    exit 1
fi

mkdir -p -- "$data_dir"
data_dir=$(cd -- "$data_dir" && pwd)
docker_args=(
    run --rm --name x2-sim --interactive
    --network host --ipc host
    --volume "$workspace:/workspace"
    --mount "type=bind,source=$data_dir,target=/x2_data"
    --env X2_DATA_DIR=/x2_data
    --volume x2-sim-data:/agibot/data/var
)

if [[ ${X2_USE_NVIDIA:-0} == 1 ]]; then
    docker_args+=(
        --runtime=nvidia --gpus all
        --env NVIDIA_DRIVER_CAPABILITIES=compute,utility,graphics,display
    )
fi

if [[ -t 0 && -t 1 ]]; then
    docker_args+=(--tty)
fi

if [[ -n ${DISPLAY:-} ]]; then
    docker_args+=(--env "DISPLAY=$DISPLAY" --env QT_X11_NO_MITSHM=1)
    docker_args+=(--volume /tmp/.X11-unix:/tmp/.X11-unix:ro)

    xauthority=${XAUTHORITY:-$HOME/.Xauthority}
    if [[ -r "$xauthority" ]]; then
        docker_args+=(
            --env XAUTHORITY=/tmp/x2-xauthority
            --env "XAUTHLOCALHOSTNAME=$(hostname)"
            --volume "$xauthority:/tmp/x2-xauthority:ro"
        )
    fi

    if [[ -d /dev/dri ]]; then
        docker_args+=(--device /dev/dri)
    fi
fi

if (( $# == 0 )); then
    set -- bash
fi

exec docker "${docker_args[@]}" "$image" "$@"
