#!/usr/bin/env bash
set -euo pipefail

HERE="$(cd -- "$(dirname -- "$0")" && pwd)"
LIB="$HERE/target/aarch64-linux-android/release/libsunset_android.so"
OUT="$HERE/target/horizon-mod/sunset.hnmod"

if ! command -v cargo-ndk >/dev/null 2>&1 && ! cargo ndk --help >/dev/null 2>&1; then
    echo "Install cargo-ndk and configure ANDROID_NDK_HOME before building." >&2
    exit 1
fi

cargo ndk -t arm64-v8a -P 26 build --release --locked --manifest-path "$HERE/Cargo.toml"
python3 "$HERE/package.py" "$LIB" "$OUT"
printf 'Built %s\n' "$OUT"
