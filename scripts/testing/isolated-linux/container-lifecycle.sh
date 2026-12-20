#!/usr/bin/env bash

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
