#!/usr/bin/env bash

source "${BASH_SOURCE[0]%/*}/owned-phase.sh"

source "${BASH_SOURCE[0]%/*}/container-lifecycle.sh"
source "${BASH_SOURCE[0]%/*}/runner-cleanup.sh"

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
    local -a command_args=("$mode") cache_args=()
    cid_path=$(docker_path "$run_dir/$stage.cid") || return 1
    current_cid_path="$run_dir/$stage.cid"
    if [[ "$stage" == prepare ]]; then
        command_args=(prepare "$mode")
    else
        offline=true
        if [[ ${KATANA_DOCKER_CACHE:-1} == 1 && -z ${CI:-} ]]; then
            local arch
            arch=$(docker_cli image inspect -f '{{.Architecture}}' "$image_id") || return 1
            case $arch in
                arm64) arch=aarch64 ;;
                amd64) arch=x86_64 ;;
                *) arch= ;;
            esac
            if [[ -n $arch ]]; then
                cache_args=(--mount "type=volume,source=katana-rust-deps-v1-$arch-$host_uid,target=/var/cache/katana-rust"
                            --env KATANA_DOCKER_CACHE=1)
            fi
        fi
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
        "${cache_args[@]}" \
        --env "CARGO_NET_OFFLINE=$offline" --env KATANA_REPO=/katana \
        "$image_id" "${command_args[@]}"; then result=0; else result=$?; fi
    finish_client "$result"
}
