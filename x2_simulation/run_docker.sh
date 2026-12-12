#!/usr/bin/env bash
set -euo pipefail

workspace=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
image=lingxi-x2-ebv:v1.0

for launcher in sim_mujoco/bin/start_sim.sh mc/bin/em_run.sh; do
    if [[ ! -x "$workspace/$launcher" ]]; then
        printf '找不到可执行的仿真脚本 %s\n' "$workspace/$launcher" >&2
        exit 1
    fi
done

if ! docker image inspect "$image" >/dev/null 2>&1; then
    printf '无法访问本地镜像 %s，请确认 Docker 可用并已构建镜像。\n' "$image" >&2
    printf 'docker build -t %s %q\n' "$image" "$workspace" >&2
    exit 1
fi

docker_args=(
    run --rm --name x2-sim --interactive
    --network host --ipc host
    --volume "$workspace:/workspace"
    --volume x2-sim-data:/agibot/data/var
)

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
