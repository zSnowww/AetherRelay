#!/usr/bin/env bash
# Builds a custom scrcpy-server-mapper JAR with:
#   1. Sub-pixel touch coordinate scaling (pf=16 -> 1/16 px precision in PointersState)
#   2. 100 ms pointer slot reuse cooldown in PointersState (prevents Unity 360 camera spikes)
#
# Output is placed at src-tauri/tools/scrcpy-server-mapper and automatically detected by
# Aether Relay's native desktop keymapper (falling back to stock scrcpy-server at pf=1).
set -euo pipefail

SCRCPY_TAG="${SCRCPY_TAG:-v3.1}"
WORK_DIR="${WORK_DIR:-/tmp/aether-scrcpy-mapper-build}"
OUT_JAR="$(cd "$(dirname "$0")/.." && pwd)/src-tauri/tools/scrcpy-server-mapper"

command -v git >/dev/null || { echo "git is required" >&2; exit 1; }
command -v java >/dev/null || { echo "java is required" >&2; exit 1; }
if [ -z "${ANDROID_SDK_ROOT:-}" ] && [ -z "${ANDROID_HOME:-}" ]; then
  if [ -d "$HOME/Android/Sdk" ]; then
    export ANDROID_SDK_ROOT="$HOME/Android/Sdk"
    export ANDROID_HOME="$HOME/Android/Sdk"
  else
    echo "Set ANDROID_SDK_ROOT to an Android SDK installation." >&2
    exit 1
  fi
fi

mkdir -p "$WORK_DIR"
if [ ! -d "$WORK_DIR/scrcpy" ]; then
  git clone --depth 1 --branch "$SCRCPY_TAG" https://github.com/Genymobile/scrcpy.git "$WORK_DIR/scrcpy"
fi

echo "Apply the pf=16 and 100ms pointer cooldown patch to:"
echo "  $WORK_DIR/scrcpy/server/src/main/java/com/genymobile/scrcpy/control/PointersState.java"
echo "Then build the server module:"
echo "  (cd '$WORK_DIR/scrcpy' && ./gradlew :server:assembleRelease)"
echo "And copy the output JAR to:"
echo "  $OUT_JAR"
