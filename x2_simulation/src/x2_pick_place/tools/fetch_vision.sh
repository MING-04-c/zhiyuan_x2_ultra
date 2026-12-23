#!/usr/bin/env bash
set -euo pipefail
base=https://raw.githubusercontent.com/AgiBot-Community/raicom2026-agibot-X2/a97761820b398b6cab12b632ce9f313c394eeb7e
cache=${X2_MODEL_CACHE:-$HOME/.cache/x2_grasp}
mkdir -p "$cache"
cd "$cache"
fetch_model() {
    if [[ ! -f "$1" ]] || ! echo "$2  $1" | sha256sum --check --status; then
        echo "正在下载 $1" >&2
        curl --retry 2 -fLSs "$base/$1" -o "$1.part"
        echo "$2  $1.part" | sha256sum --check
        mv "$1.part" "$1"
    fi
}
fetch_model yoloe_task4.onnx 805c584bcce5c86e7b8ba95151d7fe10299efc9cf3324d0163e1f824f1a861eb
fetch_model best.onnx 40c9c318800958da7438864d42260418b7884ae9ea0309d4416a3f4cf0ee7f00
