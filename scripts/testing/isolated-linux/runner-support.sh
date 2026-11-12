#!/usr/bin/env bash

source "${BASH_SOURCE[0]%/*}/owned-phase.sh"

initialize_runner_state() {
    mode=$1
    initialize_owned_state "$2"
    cleanup_active=0
    containers_started=0
    docker_pid=
    current_cid_path=
    run_dir=
    build_target_dir=
    run_label=
    image_id=
    docker_repo=
    docker_target=
    docker_evidence=
    docker_cache=
    docker_reference=
    host_uid=
    host_gid=
}

docker_cli() {
    MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*' docker "$@"
}

validate_bind_path() {
    case "$1" in
        *','*|*$'\n'*|*$'\r'*) fail 'Docker paths must not contain commas or newlines' ;;
    esac
}

docker_path() {
    local converted=$1
    if command -v cygpath >/dev/null 2>&1; then
        converted=$(cygpath -m "$1") || return 1
    fi
    validate_bind_path "$converted"
    printf '%s\n' "$converted"
}

make_output_dir() {
    [[ ! -L "$1" ]] || fail "output path must not be a symlink: $1"
    mkdir -p "$1"
    [[ -d "$1" && ! -L "$1" ]] || fail "output path must be a real directory: $1"
}

handle_interrupt() {
    if [[ "$pending_signal" == 0 ]]; then pending_signal=$1; fi
    [[ "$cleanup_active" == 0 && "$critical_section" == 0 ]] || return 0
    if [[ -n "$launcher_pid" ]]; then
        request_phase_stop || ownership_uncertain=1
        return 0
    fi
    exit "$pending_signal"
}

await_container_registration() {
    local deadline=$((SECONDS + 15)) cid
    while :; do
        if cid=$(read_valid_cid "$current_cid_path"); then
            stop_owned_container "$cid"
            return $?
        fi
        if [[ -f "$ipc_dir/$phase_id/result.json" ]] || (( SECONDS >= deadline )); then
            printf 'isolated-linux: Docker client/CID registration uncertain; lock retained\n' >&2
            return 1
        fi
        sleep 0.1
    done
}

request_phase_stop() {
    local previous=$critical_section result=0
    critical_section=1
    if [[ "$containers_started" == 1 && -n "$current_cid_path" \
        && ! -f "$ipc_dir/$phase_id/stop.json" ]]; then
        await_container_registration || result=1
    fi
    request_owned_stop || result=1
    critical_section=$previous
    return "$result"
}

run_container() {
    local stage=$1 network=$2 cid_path result offline=false
    local -a command_args=("$mode")
    cid_path=$(docker_path "$run_dir/$stage.cid") || return 1
    current_cid_path="$run_dir/$stage.cid"
    if [[ "$stage" == prepare ]]; then
        command_args=(prepare "$mode")
    else
        offline=true
    fi
    containers_started=1
    if run_owned_phase "$stage" env MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*' \
        docker run --rm --init \
        --cidfile "$cid_path" --label "$run_label" --network "$network" \
        --read-only --cap-drop ALL --security-opt no-new-privileges \
        --user "$host_uid:$host_gid" --workdir /workspace \
        --tmpfs "/tmp:rw,exec,nosuid,nodev,size=2g,uid=$host_uid,gid=$host_gid" \
        --tmpfs "/workspace/tmp:rw,exec,nosuid,nodev,size=2g,uid=$host_uid,gid=$host_gid" \
        --mount "type=bind,source=$docker_repo,target=/workspace,readonly" \
        --mount "type=bind,source=$docker_reference,target=/katana,readonly" \
        --mount "type=bind,source=$docker_target,target=/workspace/target" \
        --mount "type=bind,source=$docker_evidence,target=/d2-evidence" \
        --mount "type=bind,source=$docker_cache,target=/cache" \
        --env "CARGO_NET_OFFLINE=$offline" --env KATANA_REPO=/katana \
        "$image_id" "${command_args[@]}"; then result=0; else result=$?; fi
    finish_client "$result"
}

read_valid_cid() {
    local path=$1 value
    [[ -f "$path" && ! -L "$path" ]] || return 1
    value=$(<"$path")
    [[ "$value" =~ ^[0-9a-f]{64}$ ]] || return 1
    printf '%s\n' "$value"
}

finish_client() {
    local result=$1
    if read_valid_cid "$current_cid_path" >/dev/null; then
        docker_pid=
        return "$result"
    fi
    [[ "$result" != 0 ]] || result=1
    ownership_uncertain=1
    return "$result"
}

owned_container_state() {
    docker_cli ps -a --no-trunc --filter "id=$1" \
        --format '{{.ID}} {{.State}} io.katana.kle.isolated-run={{.Label "io.katana.kle.isolated-run"}}'
}

remove_inactive_owned_container() {
    local cid=$1 state
    if docker_cli container rm "$cid"; then return 0; fi
    state=$(owned_container_state "$cid") || return 1
    case "$state" in
        '') return 0 ;;
        "$cid running $run_label") stop_owned_container "$cid" ;;
        *) printf 'isolated-linux: cannot remove owned container: %s\n' "$state" >&2; return 1 ;;
    esac
}

stop_owned_container() {
    local cid=$1 state
    [[ "$cid" =~ ^[0-9a-f]{64}$ ]] || return 1
    state=$(owned_container_state "$cid") || return 1
    case "$state" in
        '') return 0 ;;
        "$cid created $run_label"|"$cid exited $run_label"|"$cid dead $run_label")
            remove_inactive_owned_container "$cid"; return $? ;;
        "$cid running $run_label") ;;
        *) printf 'isolated-linux: unexpected owned container state: %s\n' "$state" >&2; return 1 ;;
    esac
    if ! docker_cli stop --time 10 "$cid"; then
        state=$(owned_container_state "$cid") || return 1
        case "$state" in ''|"$cid exited $run_label"|"$cid dead $run_label") return 0 ;; esac
        printf 'isolated-linux: failed to stop owned container %s\n' "$cid" >&2
        return 1
    fi
    state=$(owned_container_state "$cid") || return 1
    case "$state" in
        ''|"$cid exited $run_label"|"$cid dead $run_label") return 0 ;;
        *) printf 'isolated-linux: owned container did not stop: %s\n' "$state" >&2; return 1 ;;
    esac
}

cleanup_containers() {
    local cid cid_file owned_ids recorded_ids=''
    for cid_file in "$run_dir/prepare.cid" "$run_dir/test.cid"; do
        if [[ -e "$cid_file" || -L "$cid_file" ]]; then
            cid=$(read_valid_cid "$cid_file") || return 1
            recorded_ids+=" $cid"
        fi
    done
    owned_ids=$(docker_cli ps -a --no-trunc --filter "label=$run_label" --format '{{.ID}}') || return 1
    for cid in $recorded_ids $owned_ids; do
        stop_owned_container "$cid" || return 1
    done
}

reap_client() {
    local result running_pid
    for running_pid in $(jobs -pr); do
        if [[ "$running_pid" == "$docker_pid" ]]; then
            printf 'isolated-linux: legacy client has no owned phase; retaining lock\n' >&2
            return 1
        fi
    done
    if wait "$docker_pid"; then result=0; else result=$?; fi
    printf 'isolated-linux: interrupted Docker client result: %s\n' "$result" >&2
    docker_pid=
}

collect_client() {
    local deadline cid
    [[ -n "$docker_pid" ]] || return 0
    deadline=$((SECONDS + 15))
    while :; do
        if cid=$(read_valid_cid "$current_cid_path"); then
            if ! stop_owned_container "$cid"; then
                reap_client
                return 1
            fi
            reap_client
            return $?
        fi
        if ! kill -0 "$docker_pid" 2>/dev/null; then
            printf 'isolated-linux: Docker client exited before a valid CID was recorded\n' >&2
            reap_client
            return 1
        fi
        if (( SECONDS >= deadline )); then
            printf 'isolated-linux: timed out waiting for Docker client/CID cleanup\n' >&2
            reap_client
            return 1
        fi
        sleep 0.1
    done
}

cleanup_build_output() {
    local mount_source mount_target
    local -a cleanup_command
    [[ -n "$build_target_dir" ]] || return 0
    [[ "$build_target_dir" == "$run_dir/build-target" ]] || return 1
    [[ ! -e "$build_target_dir" && ! -L "$build_target_dir" ]] && return 0
    [[ -d "$run_dir" && ! -L "$run_dir" && -d "$build_target_dir" && ! -L "$build_target_dir" ]] || return 1
    cleanup_command=(python3 -B - "$build_target_dir")
    case "${OSTYPE:-}" in
        msys*|cygwin*)
            # WHY: Linux の fd ベース削除を使い、Windows のパス走査と削除の競合を避ける。
            [[ "$image_id" =~ ^sha256:[0-9a-f]{64}$ ]] || return 1
            mount_source=$(docker_path "$run_dir") || return 1
            mount_target="/run/${run_dir##*/}"
            cleanup_command=(docker_cli run --rm --interactive --label "$run_label"
                --network none --read-only --cap-drop ALL --security-opt no-new-privileges
                --user "$host_uid:$host_gid" --workdir /run
                --mount "type=bind,source=$mount_source,target=$mount_target"
                --entrypoint python3 "$image_id" -B - "$mount_target/build-target")
            ;;
        *)
            if rmdir "$build_target_dir" 2>/dev/null; then return 0; fi
            ;;
    esac
    "${cleanup_command[@]}" <<'PYTHON'
from pathlib import Path
import shutil
import sys

target = Path(sys.argv[1])
if not target.exists() and not target.is_symlink():
    sys.exit(0)
if not target.is_dir() or target.resolve() != target or not target.parent.name.startswith("run."):
    sys.exit("invalid isolated build output")
if not shutil.rmtree.avoids_symlink_attacks:
    sys.exit("isolated build output cannot be safely removed on this host")
# WHY: 実行の証跡が出力内にある場合は実行ディレクトリへ退避する。
evidence = target.parent / "build-evidence"
suffixes = {".log", ".raw", ".json", ".jsonl", ".png", ".xwd", ".xml",
            ".profraw", ".profdata", ".lcov", ".md", ".txt", ".pdf"}
for path in target.rglob("*"):
    relative = path.relative_to(target)
    if (path.is_symlink() or not path.is_file() or path.suffix.lower() not in suffixes
            or ".fingerprint" in relative.parts or path.name in {".rustc_info.json", ".future-incompat-report.json"}):
        continue
    destination = evidence / relative
    if path.resolve() != path or destination.resolve() != destination or destination.exists():
        sys.exit("isolated build evidence destination is not safe")
    destination.parent.mkdir(parents=True, exist_ok=True)
    path.rename(destination)
shutil.rmtree(target)
PYTHON
}

cleanup() {
    local result=$1 cleanup_failed=0 cleanup_quiesced=1
    trap - EXIT
    cleanup_active=1
    cleanup_owned_phase || cleanup_failed=1
    if [[ "$containers_started" == 1 ]]; then
        collect_client || cleanup_failed=1
        cleanup_containers || cleanup_failed=1
    fi
    if [[ "$cleanup_failed" == 0 ]]; then
        if ! cleanup_build_output; then
            cleanup_failed=1
            # WHY: Docker CLI が終了しても、起動済みの回収コンテナが残る場合がある。
            if [[ -n "$run_label" ]] && ! cleanup_containers; then
                printf 'isolated-linux: cleanup container state uncertain; lock retained\n' >&2
                cleanup_quiesced=0
            fi
        fi
        if [[ "$cleanup_quiesced" == 1 ]]; then
            release_runner_resources || cleanup_failed=1
        fi
    else
        printf 'isolated-linux: cleanup incomplete; lock retained: %s\n' "$lock_dir" >&2
    fi
    if [[ "$cleanup_failed" != 0 ]]; then
        if [[ "$ipc_state" != none ]]; then
            printf 'isolated-linux: ownership diagnostics retained: %s (lock %s)\n' "$ipc_dir" "$lock_dir" >&2
        fi
        printf 'isolated-linux: cleanup failed (original exit %s, lock state %s)\n' "$result" "$lock_state" >&2
        if [[ "$result" == 0 ]]; then result=1; fi
    fi
    if [[ "$result" == 0 && "$pending_signal" != 0 ]]; then result=$pending_signal; fi
    exit "$result"
}
