#!/usr/bin/env bash
set -euo pipefail

[[ $# -ge 2 ]] || exit 2
case "$1" in
    sweep|clean) maintenance=$1 ;;
    *) exit 2 ;;
esac
shift

source "${BASH_SOURCE[0]%/*}/owned-phase.sh"
runner_lock=$(target_lock_dir)
initialize_owned_state "$runner_lock"

finish() {
    local result=$?
    trap - EXIT
    if ! cleanup_owned_phase || ! release_runner_resources; then
        printf 'isolated-linux: target maintenance cleanup failed; check %s\n' "$lock_dir" >&2
        exit 125
    fi
    exit "$result"
}

trap finish EXIT
trap 'pending_signal=130' INT
trap 'pending_signal=143' TERM
initialize_owned_ipc
if ! acquire_runner_lock; then
    if [[ "$lock_state" == none ]]; then
        printf 'Cargo clean refused safely: target lease is held by another managed operation\n' >&2
        exit 75
    fi
    exit 125
fi

"$@" sweep --time 7 || true
[[ "$pending_signal" == 0 ]] || exit "$pending_signal"
if [[ "$maintenance" == clean ]]; then
    if "$@" clean; then result=0; else result=$?; fi
    [[ "$pending_signal" == 0 ]] || exit "$pending_signal"
    exit "$result"
fi
