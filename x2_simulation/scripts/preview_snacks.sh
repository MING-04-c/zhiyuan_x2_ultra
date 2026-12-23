#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
export PYTHONPATH="$PWD/src/x2_wrist_cameras${PYTHONPATH:+:$PYTHONPATH}"
runner=(python3)
cuda_packages="$PWD/.cache/preview-cuda"
if [[ ${1:-} == --install-cuda ]]; then
    if [[ ! -e /.dockerenv ]]; then
        echo '请进入已挂载 NVIDIA 显卡的 x2-sim 容器，再运行此选项。' >&2
        exit 1
    fi
    nvidia-smi -L
    if [[ -d $cuda_packages ]]; then
        echo "已有 CUDA 依赖目录 $cuda_packages"
        exit 0
    fi
    mkdir -p "$PWD/.cache"
    cuda_stage=$(mktemp -d "$PWD/.cache/preview-cuda.XXXXXX")
    trap 'rm -rf -- "$cuda_stage"' EXIT
    python3 -m pip install --no-cache-dir --target "$cuda_stage" \
        'onnxruntime-gpu[cuda,cudnn]==1.23.2' 'numpy<2'
    mv -T -- "$cuda_stage" "$cuda_packages"
    echo 'CUDA 依赖已安装。运行 ./scripts/preview_snacks.sh --device cuda 验证。'
    exit 0
fi
if [[ -e /.dockerenv ]]; then
    export FASTRTPS_DEFAULT_PROFILES_FILE="${FASTRTPS_DEFAULT_PROFILES_FILE:-$PWD/scripts/preview_fastdds.xml}"
    if [[ " $* " == *" --execute-localization "* ]]; then
        set +u
        source /opt/ros/humble/setup.bash
        source /workspace/aimdk/install/local_setup.bash
        set -u
    fi
    export X2_MODEL_CACHE="$PWD/.cache/x2_grasp"
    # Existing Humble containers can use the workspace runtime until rebuilt.
    if ! python3 -c 'import tkinter, onnxruntime' 2>/dev/null; then
        tk_lib="$PWD/.cache/preview-tk/usr/lib"
        export LD_LIBRARY_PATH="$tk_lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        export PYTHONPATH="$tk_lib/python3.10:$tk_lib/python3.10/lib-dynload:$PWD/.cache/preview-py310:$PYTHONPATH"
        if [[ -d "$PWD/.cache/preview-fonts" ]]; then
            mkdir -p "$HOME/.local/share/fonts"
            ln -sfn "$PWD/.cache/preview-fonts" "$HOME/.local/share/fonts/x2-preview"
        fi
        python3 -c 'import tkinter, onnxruntime' || {
            echo '预览依赖缺失，请用更新后的 Dockerfile 构建镜像。' >&2
            exit 1
        }
    fi
    if [[ -f "$cuda_packages/onnxruntime/capi/libonnxruntime_providers_cuda.so" ]]; then
        export PYTHONPATH="$cuda_packages:$PYTHONPATH"
        for cuda_lib in "$cuda_packages"/nvidia/*/lib; do
            [[ -d $cuda_lib ]] || continue
            export LD_LIBRARY_PATH="$cuda_lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        done
    fi
else
    export X2_MODEL_CACHE="$HOME/.cache/x2_grasp"
    runner=(uv run --no-project --with onnxruntime==1.32.0 --with opencv-python-headless==5.1.0.95 python)
fi
bash src/x2_pick_place/tools/fetch_vision.sh
exec "${runner[@]}" src/x2_pick_place/tools/preview.py --model "$X2_MODEL_CACHE/yoloe_task4.onnx" "$@"
