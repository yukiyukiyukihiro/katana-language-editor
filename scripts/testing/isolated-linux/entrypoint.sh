#!/usr/bin/env bash
set -euo pipefail

fail() {
    printf 'isolated-linux: %s\n' "$1" >&2
    exit 2
}

stage='test'
if [[ $# -eq 2 && "$1" == prepare ]]; then
    stage=prepare
    shift
fi
[[ $# -eq 1 ]] || fail 'expected unit, pre-push, prepare unit, or prepare pre-push'
case "$1" in
    unit) task=unit-test ;;
    pre-push) task=pre-push-check ;;
    *) fail 'mode must be unit or pre-push' ;;
esac

[[ -d /workspace && -r /workspace/.git ]] || fail 'repository source or .git is unavailable'
awk '$5 == "/workspace" && $6 ~ /(^|,)ro(,|$)/ { found=1 } END { exit !found }' /proc/self/mountinfo \
    || fail '/workspace must be a read-only bind mount'
[[ ! -e /var/run/docker.sock && ! -L /var/run/docker.sock \
    && ! -e /run/docker.sock && ! -L /run/docker.sock ]] \
    || fail 'Docker socket must not be available'
[[ -w /workspace/target && -w /workspace/tmp && -w /cache && -w /d2-evidence ]] \
    || fail 'isolated output mounts are not writable'
[[ -d /katana && -r /katana/.git ]] \
    || fail 'fixed KatanA reference seed is unavailable'
awk '$5 == "/katana" && $6 ~ /(^|,)ro(,|$)/ { found=1 } END { exit !found }' /proc/self/mountinfo \
    || fail '/katana must be a read-only bind mount'
python3 -B /workspace/scripts/testing/isolated-linux/reference_seed.py verify \
    --manifest /workspace/docs/v0-1-0-source-closure-roots.json \
    --seed /katana

mkdir -p /tmp/kle-home
export HOME=/tmp/kle-home
export CARGO_HOME=/cache
export CARGO_TARGET_DIR=/workspace/target
export KLE_D2_LOCAL_EVIDENCE_DIR=/d2-evidence
export CARGO_BUILD_JOBS=1
export JOBS=1
export TMPDIR=/tmp
git config --global --add safe.directory /workspace

# cargo fetch は比較ツールの build.rs が要求する静的ライブラリを取得しない。
if [[ "$task" == pre-push-check ]]; then
    export RUSTY_V8_ARCHIVE="$CARGO_TARGET_DIR/kle-oracle-v8.a.gz"
    RUSTY_V8_ARCHIVE_SHA256=$(python3 -B /workspace/scripts/testing/isolated-linux/oracle_v8.py "$stage" "$RUSTY_V8_ARCHIVE")
    export RUSTY_V8_ARCHIVE_SHA256
fi

if [[ "$stage" == prepare ]]; then
    cargo fetch --locked --manifest-path /workspace/Cargo.toml
    if [[ "$task" == pre-push-check ]]; then
        cargo fetch --locked --manifest-path /workspace/tools/katana-authoring-oracle/Cargo.toml
        cargo fetch --locked --manifest-path /workspace/tools/katana-authoring-oracle/formatting-reference/Cargo.toml
        cargo fetch --locked --manifest-path /workspace/tools/katana-authoring-oracle/history-locked/Cargo.toml
    fi
    exit 0
fi

# tmpfs でホスト側のディレクトリが隠れるため、通常の検査が使う親を作る。
mkdir -p /workspace/tmp/acceptance
export CARGO_NET_OFFLINE=true
exec xvfb-run --auto-servernum --server-args='-screen 0 1280x1024x24 -nolisten tcp' bash /workspace/scripts/testing/isolated-linux/with-dependency-cache.sh just JOBS=1 "$task"
