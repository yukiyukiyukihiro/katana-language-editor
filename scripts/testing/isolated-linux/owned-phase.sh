#!/usr/bin/env bash

# WHY: Cargo の掃除で検査の所有記録が消えない場所を使う。
target_lock_dir() {
    local git_dir
    git_dir=$(git rev-parse --absolute-git-dir) || return 1
    printf '%s/kle-isolated-linux.lock\n' "$git_dir"
}

initialize_owned_state() {
    lock_dir=$1
    pending_signal=0
    critical_section=0
    ownership_uncertain=0
    lock_state=none
    ipc_state=none
    ipc_dir=
    ipc_token=
    phase_sequence=0
    phase_id=
    launcher_pid=
    owned_launcher="${BASH_SOURCE[0]%/*}/owned_process.py"
}

owned_ipc() {
    python3 -B "$owned_launcher" "$1" "$ipc_dir" "$ipc_token" "${@:2}"
}

initialize_owned_ipc() {
    critical_section=1
    ipc_state=acquiring
    ipc_dir=$(mktemp -d "${TMPDIR:-/tmp}/kle-owned.XXXXXXXXXXXX") || return 1
    if ipc_token=$(python3 -B "$owned_launcher" create "$ipc_dir"); then
        ipc_state=owned
    else
        return 1
    fi
    critical_section=0
    [[ "$pending_signal" == 0 ]] || exit "$pending_signal"
}

request_owned_stop() {
    local previous=$critical_section result
    [[ -n "$phase_id" ]] || return 0
    critical_section=1
    if owned_ipc request "$phase_id" "${pending_signal:-143}"; then result=0; else result=$?; fi
    critical_section=$previous
    return "$result"
}

wait_owned_phase() {
    local result
    [[ -n "$launcher_pid" ]] || return 0
    while :; do
        if wait "$launcher_pid"; then result=0; else result=$?; fi
        if [[ "$pending_signal" != 0 ]]; then
            request_phase_stop || ownership_uncertain=1
        fi
        # trap で中断された wait は完了ではない。終了 record も別に検証する。
        if ! jobs -pr | while IFS= read -r pid; do
            [[ "$pid" != "$launcher_pid" ]] || exit 1
        done; then
            continue
        fi
        break
    done
    if ! owned_ipc check "$phase_id"; then ownership_uncertain=1; fi
    launcher_pid=
    phase_id=
    return "$result"
}

run_owned_phase() {
    local name=$1 result
    shift
    critical_section=1
    phase_sequence=$((phase_sequence + 1))
    phase_id=$phase_sequence
    owned_ipc prepare "$phase_id" || return 1
    if [[ "$pending_signal" != 0 ]]; then
        request_owned_stop || ownership_uncertain=1
    fi
    python3 -B "$owned_launcher" run "$ipc_dir" "$ipc_token" "$phase_id" "$name" -- "$@" &
    launcher_pid=$!
    critical_section=0
    if [[ "$pending_signal" != 0 ]]; then
        request_phase_stop || ownership_uncertain=1
    fi
    if wait_owned_phase; then result=0; else result=$?; fi
    [[ "$ownership_uncertain" == 0 ]] || return 125
    [[ "$pending_signal" == 0 ]] || exit "$pending_signal"
    return "$result"
}

acquire_runner_lock() {
    local result
    critical_section=1
    lock_state=acquiring
    if owned_ipc acquire "$lock_dir"; then
        lock_state=owned
        result=0
    else
        result=$?
        if [[ "$result" == 1 ]]; then lock_state=none; fi
    fi
    critical_section=0
    [[ "$pending_signal" == 0 ]] || exit "$pending_signal"
    return "$result"
}

cleanup_owned_phase() {
    if [[ -n "$launcher_pid" ]]; then
        if [[ "$pending_signal" == 0 ]]; then pending_signal=143; fi
        request_phase_stop || ownership_uncertain=1
        wait_owned_phase || :
    fi
    [[ "$ownership_uncertain" == 0 && "$ipc_state" != acquiring && "$lock_state" != acquiring ]]
}

release_runner_resources() {
    [[ "$lock_state" != acquiring ]] || return 1
    if [[ "$ipc_state" == owned ]]; then
        owned_ipc finalize || return 1
        ipc_state=none
        lock_state=none
    fi
}
