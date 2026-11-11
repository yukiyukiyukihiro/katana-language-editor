#!/usr/bin/env bash
set -euo pipefail

reject() {
    printf '%s\n' "$1" >&2
    exit 2
}

canonicalize_output_path() {
    local path=$1 current component candidate index
    local -a components

    [[ "$path" == /* ]] || path="$PWD/$path"
    IFS='/' read -r -a components <<< "$path"
    current=/
    for ((index = 0; index < ${#components[@]}; index++)); do
        component=${components[index]}
        case "$component" in
            ''|.) continue ;;
            ..) current=${current%/*}; [[ -n "$current" ]] || current=/ ;;
            *)
                if [[ "$current" == / ]]; then
                    candidate="/$component"
                else
                    candidate="$current/$component"
                fi
                if [[ -d "$candidate" ]]; then
                    current=$(cd -P -- "$candidate" && pwd -P) ||
                        reject 'Unable to resolve plan and output paths.'
                else
                    current=$candidate
                fi
                ;;
        esac
    done
    printf '%s\n' "$current"
}

paths_overlap() {
    (
    shopt -s nocasematch
    local plan_path=$1 output_path=$2
    [[ "$plan_path" == "$output_path" ||
        "$plan_path" == "$output_path"/* ||
        "$output_path" == "$plan_path"/* ]]
    )
}

[[ $# -eq 6 ]] || reject 'Expected source directory, mapping, profile, run ID, plan and output.'
source_dir=$1
mapping=$2
profile=$3
run_id=$4
plan=$5
output=$6

case "$profile:${RUNNER_OS:-}" in
    macos-latest:macOS|windows-latest:Windows|ubuntu-latest:Linux) ;;
    *) reject "Consumer profile does not match the runner OS: $profile" ;;
esac
[[ -n "$run_id" ]] || reject 'A source closure run ID is required.'
[[ -n "$plan" && -n "$output" ]] || reject 'A plan and output path are required.'
[[ "$plan$output" != *$'\n'* && "$plan$output" != *$'\r'* ]] ||
    reject 'Plan and output paths must not contain line breaks.'
if [[ "${RUNNER_OS:-}" == Windows ]]; then
    [[ "$plan$output" != *\\* && "$plan" != /* && "$output" != /* &&
        ! "$plan" =~ ^[[:alpha:]]: && ! "$output" =~ ^[[:alpha:]]: ]] ||
        reject 'Windows plan and output paths must use relative POSIX spelling.'
fi
canonical_plan=$(canonicalize_output_path "$plan")
canonical_output=$(canonicalize_output_path "$output")
paths_overlap "$canonical_plan" "$canonical_output" &&
    reject 'Plan and output paths must not be equal or nested.'
[[ ! -e "$plan" && ! -L "$plan" && ! -e "$output" && ! -L "$output" ]] ||
    reject 'Plan and output paths must not already exist.'
[[ -n "$source_dir" ]] || reject 'A canonical source directory is required.'
for required in "$mapping" "$source_dir"/{leaf-manifest,source-closure,branch-catalog}.json; do
    [[ -f "$required" && ! -L "$required" && -s "$required" ]] ||
        reject "Missing or invalid consumer input: $required"
done

source_args=(
    --input "$source_dir/leaf-manifest.json"
    --source-closure "$source_dir/source-closure.json"
    --branches "$source_dir/branch-catalog.json"
    --mapping "$mapping"
    --profile-id "$profile"
    --run-id "$run_id"
)

cargo run --locked -p katana-parity-check -- source-closure emit-consumer-plan \
    "${source_args[@]}" --output "$plan"
cargo run --locked -p kle-storybook -- --consumer-artifact-plan \
    --consumer-plan-input "$plan" --artifact-output "$output"
cargo run --locked -p katana-parity-check -- source-closure validate-consumer-artifact \
    "${source_args[@]}" --artifact-dir "$output"
