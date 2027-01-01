#!/usr/bin/env bash
set -euo pipefail

usage() {
    printf 'Usage: run-isolated-linux.sh {unit|pre-push}\n' >&2
    exit 2
}

[[ $# -eq 1 ]] || usage
case "$1" in
    unit|pre-push) mode=$1 ;;
    *) usage ;;
esac

fail() {
    printf 'isolated-linux: %s\n' "$1" >&2
    exit 2
}

command -v docker >/dev/null 2>&1 || fail 'Docker is required; native fallback is disabled'
case "${OSTYPE:-}" in
    msys*|cygwin*) command -v cygpath >/dev/null 2>&1 || fail 'Windows shell requires cygpath; runtime validation is pending' ;;
esac
repo_root=$(git rev-parse --show-toplevel)
repo_root=$(cd "$repo_root" && pwd -P)
[[ -d "$repo_root/.git" && ! -L "$repo_root/.git" ]] \
    || fail 'repository must have an in-place .git directory'
context_dir="$repo_root/scripts/testing/isolated-linux"
reference_manifest="$repo_root/docs/v0-1-0-source-closure-roots.json"
reference_source=${KATANA_REPO:-$repo_root/../katana}
cd "$repo_root"
if [[ "$mode" == pre-push && "$(uname -s)" == Darwin ]]; then
    exec bash "$context_dir/colima-pre-push.sh"
fi
source scripts/testing/isolated-linux/runner-support.sh
runner_lock=$(target_lock_dir) || fail 'cannot locate isolated Linux runner lock'
initialize_runner_state "$mode" "$runner_lock"
trap 'cleanup "$?"' EXIT
trap 'handle_interrupt 130' INT
trap 'handle_interrupt 143' TERM
trap 'handle_interrupt 143' HUP
validate_bind_path "$repo_root"
[[ -f "$repo_root/Cargo.toml" && -f "$context_dir/Dockerfile" && -f "$context_dir/entrypoint.sh" ]] \
    || fail 'required repository or build-context path is missing'

initialize_owned_ipc
run_owned_phase validate python3 -B "$context_dir/reference_seed.py" validate \
    --manifest "$reference_manifest" --source "$reference_source"

output_dir="$repo_root/target/isolated-linux"
cache_dir="$output_dir/cargo-home"
acquire_runner_lock || fail "cannot acquire isolated Linux runner lock: $runner_lock"
make_output_dir "$repo_root/target"
make_output_dir "$repo_root/tmp"
make_output_dir "$output_dir"
make_output_dir "$cache_dir"

run_dir=$(mktemp -d "$output_dir/run.XXXXXXXXXXXX")
build_target_dir="$run_dir/build-target"
run_owned_phase materialize python3 -B "$context_dir/reference_seed.py" materialize \
    --manifest "$reference_manifest" --source "$reference_source" \
    --destination "$run_dir/reference" >"$run_dir/reference-source.json"
run_token=${run_dir##*/}
run_label="io.katana.kle.isolated-run=$run_token"
image_id_file="$run_dir/image-id"
docker_repo=$(docker_path "$repo_root")
docker_target=$(docker_path "$build_target_dir")
docker_evidence=$(docker_path "$run_dir/d2-evidence")
docker_cache=$(docker_path "$cache_dir")
docker_context=$(docker_path "$context_dir")
docker_reference=$(docker_path "$run_dir/reference")
docker_iid=$(docker_path "$image_id_file")
host_uid=$(id -u)
host_gid=$(id -g)
run_owned_phase build env MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*' \
    docker build --iidfile "$docker_iid" -f "$docker_context/Dockerfile" "$docker_context"
[[ -s "$image_id_file" ]] || fail 'Docker did not produce an image ID'
image_id=$(<"$image_id_file")
[[ "$image_id" =~ ^sha256:[0-9a-f]{64}$ ]] || fail 'Docker produced an invalid image ID'

make_output_dir "$build_target_dir"
make_output_dir "$run_dir/d2-evidence"
printf 'isolated-linux: D2 evidence directory: %s\n' "$run_dir/d2-evidence"
run_container prepare bridge
run_container test none
