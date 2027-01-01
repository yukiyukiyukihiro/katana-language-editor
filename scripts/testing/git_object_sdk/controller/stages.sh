#!/usr/bin/env bash
set -euo pipefail

root=/Users/hiroyuki_furuno/works/private/katana-language-editor
candidate="$root/tmp/acceptance/sdk-dual-graph-fresh-controller-20261023-attempt-02"
frame="$candidate/frame"
guard="$frame/controller/frame_guard.py"
out=${KLE_GATE_OUTPUT:?Output directory required}
OWNED_CONTROL="$frame/controller/owned_control.py"
source "$frame/controller/anchor.sh"
flags=(-D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::todo
  -D clippy::unimplemented -D clippy::dbg_macro -D clippy::panic -D clippy::wildcard_imports)
export CARGO_BUILD_JOBS=1 CARGO_NET_OFFLINE=true RUST_TEST_THREADS=1
export CARGO_INCREMENTAL=0 RAYON_NUM_THREADS=1
readonly target="$root/tmp/acceptance/kle-owned-runtime-build-20261022"
export CARGO_TARGET_DIR="$target" KATANA_AUTHORING_ORACLE_TARGET="$target"
export KATANA_REPO="$root/../katana" RUNNER_TEMP="$out/reference-cache"
export RUSTUP_TOOLCHAIN=1.99.1
mkdir -p "$RUNNER_TEMP"

python3 -I -S -B "$guard" wait-ready --frame "$frame" --repo "$root"

stage() {
  local name=$1
  shift
  printf 'running\n' > "$out/$name.state"
  set +e
  "$@" > "$out/$name.log" 2>&1
  local command_result=$?
  local result=$command_result
  set -e
  if [[ $name == tab-group-owner-regression ]]; then
    printf '%s\n' "$command_result" > "$out/$name.command-exit.txt"
    if [[ $result -eq 0 ]]; then
      set +e
      python3 -I -S -B "$guard" verify-owner-stage --frame "$frame" --repo "$root" --log "$out/$name.log"
      result=$?
      set -e
    fi
  fi
  printf '%s\n' "$result" > "$out/$name.exit.txt"
  if [[ $result -eq 0 ]]; then
    printf 'done\n' > "$out/$name.state"
  else
    printf 'failed\n' > "$out/$name.state"
  fi
  tail -n 26 "$out/$name.log"
  [[ $result -eq 0 ]] || exit "$result"
}

sdk_generate_metadata() {
  # 両metadataは同じ監視stage内で直列生成し、共通receiptに結合する。
  python3 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$candidate/fresh-start.json" || return 1
  python3 -I -S -B "$guard" generate --frame "$frame" --repo "$root" || return 1
  python3 -I -S -B "$guard" seal-output --frame "$frame" --repo "$root" \
    --output-seal "$candidate/generated-output-seal.json"
}

sdk_audit() {
  python3 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$candidate/fresh-start.json" || return 1
  python3 -I -S -B "$guard" verify-output --frame "$frame" --repo "$root" \
    --output-seal "$candidate/generated-output-seal.json" || return 1
  local acceptance_result=0
  env -u PYTHONPATH /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3 -B -m scripts.testing.git_object_sdk.acceptance --frame "$frame" || acceptance_result=$?
  python3 -I -S -B "$guard" verify-acceptance --frame "$frame" --repo "$root" || return 1
  python3 -I -S -B "$guard" verify-output --frame "$frame" --repo "$root" \
    --output-seal "$candidate/generated-output-seal.json" || return 1
  python3 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$candidate/fresh-start.json" || return 1
  return "$acceptance_result"
}

stage sdk-metadata-generation sdk_generate_metadata
stage sdk-stable-audit sdk_audit
stage workspace-ast-lint just JOBS=1 ast-lint
stage host-strict-clippy cargo clippy -p kle-storybook-host --all-targets --all-features --locked --offline -j1 -- "${flags[@]}"
stage storybook-strict-clippy cargo clippy -p kle-storybook --all-targets --all-features --locked --offline -j1 -- "${flags[@]}"
stage tab-group-owner-regression cargo test -p kle-storybook-host --lib --all-features --locked --offline -j1 workspace_owner::tests::transitions::create_group_with_members_opens_first_and_queues_the_rest -- --exact --color never
stage rendered-root-test cargo test -p kle-storybook-host --lib --all-features --locked --offline -j1 rendered_root_tests -- --nocapture
stage host-library-test cargo test -p kle-storybook-host --lib --all-features --locked --offline -j1
stage kuc-contract-binary-test cargo test -p kle-kuc-contract-check --bin kle-kuc-contract-check --all-features --locked --offline -j1
stage msrv-core-strict-clippy env RUSTUP_TOOLCHAIN=1.95.0 cargo clippy -p katana-language-editor --all-targets --all-features --locked --offline -j1 -- "${flags[@]}"
stage storybook-binary-test cargo test -p kle-storybook --bin kle-storybook --all-features --locked --offline -j1 -- --skip window::native_copy::d07_app_copy_repeats_with_real_system_clipboard
stage workspace-format-check cargo fmt --all -- --check
