#!/usr/bin/env bash
# Run a foreground VIctory launcher with the compact voice archive mounted.
set -euo pipefail
if (( $# < 4 )); then
    echo "Usage: $0 GAME_DIR MODS_DIR AUDIO_DIR {--verify | LAUNCHER [args...]}" >&2
    exit 2
fi
here=$(cd -- "$(dirname -- "$0")" && pwd -P)
original=$(realpath -e -- "$1/pack/story000/story000.rpf")
mods=$(realpath -e -- "$2")
audio=$(realpath -e -- "$3")
shift 3
(
    cd -- "$audio"
    sha256sum --check "$here/pack.sha256"
)
if [[ $1 == --verify ]]; then
    echo "Checking original archive..."
    digest=$(sha256sum < "$original")
    [[ ${digest%% *} == 4d7f87158a1be7e5e4f15ef195ddaa804be94d2ecaafaa9172150f7b6b8abf94 ]] || {
        echo "Incorrect original archive" >&2
        exit 1
    }
    echo "Checking the virtual archive..."
    digest=$(cd -- "$audio" && "$here/vicki" "$original" --stream | sha256sum)
    [[ ${digest%% *} == 60f936f0e358ac7b65c31cb28d90f3640b42191b85bdab0c6a23e3ed11692c3c ]] || {
        echo "Incorrect virtual archive" >&2
        exit 1
    }
    echo "Verified Vicki voice archive"
    exit 0
fi
mount="$mods/rpf/pack/story000"
mkdir -p -- "$mount" "$mods/loose"
exec 9>"$mods/.vicky-voices.lock"
flock -n 9 || { echo "Voice pack already in use" >&2; exit 1; }
if mountpoint -q "$mount" || [[ -n $(ls -A -- "$mount") ]]; then
    echo "Please use an empty, unmounted directory at $mount" >&2
    exit 1
fi
(cd -- "$audio" && "$here/vicki" "$original" "$mount" 9>&-)
trap 'fusermount3 -u "$mount"' EXIT
"$@" 9>&-
