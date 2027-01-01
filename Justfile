# ============================================================
# katana-language-editor - Development Justfile
# ============================================================
# Stable local, CI/CD, and release task entrypoint.
# Usage:
#   just
#   just <recipe>
#   just VERSION=vX.Y.Z release-check
# ============================================================

set shell := ["bash", "-uc"]

REPO_ROOT := justfile_directory()
RTK := env_var_or_default("RTK", `command -v rtk 2> /dev/null || true`)
RTK_CMD := if RTK == "" { "" } else { RTK + " " }
JOBS := env_var_or_default("JOBS", "2")
CARGO := env_var_or_default("CARGO", RTK_CMD + "cargo")
CARGO_RAW := if RTK == "" { CARGO } else { RTK + " proxy cargo" }
VERSION := env_var_or_default("VERSION", `awk -F '"' '/^version = / { print $2; exit }' Cargo.toml`)
VERSION_BARE := replace(VERSION, "v", "")
TAG := "v" + VERSION_BARE
COVERAGE_MIN_LINES := env_var_or_default("COVERAGE_MIN_LINES", "64")
RELEASE_REPO := env_var_or_default("RELEASE_REPO", "yukiyukiyukihiro/katana-language-editor")
KDV_REPO_NAME := env_var_or_default("KDV_REPO_NAME", "HiroyukiFuruno/katana-document-viewer")
KUC_MANIFEST := env_var_or_default("KUC_MANIFEST", "../katana-ui-core/Cargo.toml")
KUC_REPO := env_var_or_default("KUC_REPO", "../katana-ui-core")
KATANA_REPO := env_var_or_default("KATANA_REPO", "")
KATANA_HOST_E2E_TARGET := env_var_or_default("KATANA_HOST_E2E_TARGET", "/tmp/katana-host-e2e-target")
KATANA_AUTHORING_ORACLE_TARGET := env_var_or_default("KATANA_AUTHORING_ORACLE_TARGET", REPO_ROOT + "/target")
KDV_REPO := env_var_or_default("KDV_REPO", "../katana-document-viewer")
SOURCE_CLOSURE_ROOT := env_var_or_default("SOURCE_CLOSURE_ROOT", "target/source-closure")
SOURCE_CLOSURE_RUN_ID := env_var_or_default("SOURCE_CLOSURE_RUN_ID", "")
SOURCE_CLOSURE_INPUT := env_var_or_default("SOURCE_CLOSURE_INPUT", SOURCE_CLOSURE_ROOT + "/" + SOURCE_CLOSURE_RUN_ID + "/assembled/source-closure-input.json")
D2_NATIVE_RECEIPT := env_var_or_default("D2_NATIVE_RECEIPT", "")
STORYBOOK_MOTION_ARTIFACT_OUTPUT := env_var_or_default("STORYBOOK_MOTION_ARTIFACT_OUTPUT", "")

export RUSTFLAGS := env_var_or_default("RUSTFLAGS", "-D warnings")

default: help

# Show this help
help:
    @just --list --unsorted

# Apply Rust formatting
fmt:
    {{CARGO}} fmt --all

# Check Rust formatting
fmt-check:
    {{CARGO}} fmt --all -- --check

# Linuxでは両描画系が共有するFontconfigのリンク方式を先に検査する。
check-fontconfig:
    if [[ "$(uname -s)" == Linux ]]; then {{CARGO}} check --locked -p egui_system_font_provider -p fontique@0.14; fi

# 要件と承認済み参照の不一致を、重い全件検査より先に検出する。
check-reviewed-references:
    python3 -B scripts/governance/pre_push_contract.py
    python3 -B scripts/governance/reviewed_references.py

# Check workspace type safety
check-types: check-reviewed-references check-fontconfig release-compatibility-check
    {{CARGO}} check --workspace --locked

# Run strict Clippy checks
lint:
    {{CARGO}} clippy -j {{JOBS}} --workspace --all-targets --all-features --locked -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::todo -D clippy::unimplemented -D clippy::dbg_macro -D clippy::panic -D clippy::wildcard_imports

# Run Rust syntax based structural checks
ast-lint:
    {{CARGO}} test -j {{JOBS}} -p kle-linter ast_linter --locked -- --nocapture
    {{CARGO}} test -j {{JOBS}} -p kle-linter --test ast_linter ast_linter_workspace_rules --locked -- --nocapture

# Launch the interactive KLE Storybook window
storybook:
    {{CARGO}} run --locked -p kle-storybook -- --interactive

# Run a live window smoke check for the KLE Storybook
storybook-window-smoke:
    {{CARGO}} run --locked -p kle-storybook -- --interactive --frames 2

# Verify Storybook state/event/action/callback roundtrips
storybook-interaction-check:
    {{CARGO}} test -p kle-storybook --locked -- --test-threads=1

# Verify typed image intent only; live KatanA clipboard acquisition is intentionally unproven
katana-host-e2e:
    just katana-host-e2e-no-live-clipboard-acquisition

# Require an explicit KatanA checkout only for commands that inspect or execute it.
require-katana-repo:
    test -n "{{KATANA_REPO}}" || { printf '%s\n' 'KATANA_REPO is required for this KatanA host/source-closure command.' >&2; exit 2; }
    git -C "{{KATANA_REPO}}" rev-parse --show-toplevel >/dev/null

# Verify KLE -> KatanA host integration without invoking OS clipboard acquisition
katana-host-e2e-no-live-clipboard-acquisition: require-katana-repo
    KATANA_REPO="{{KATANA_REPO}}" CARGO_TARGET_DIR="{{KATANA_HOST_E2E_TARGET}}" {{CARGO}} test --manifest-path tools/katana-host-e2e/Cargo.toml --locked

# Verify ContextMenu parity through the actual KLE/KatanA host input suite.
katana-host-e2e-context-menu: require-katana-repo
    KATANA_REPO="{{KATANA_REPO}}" CARGO_TARGET_DIR="{{KATANA_HOST_E2E_TARGET}}" {{CARGO}} test --manifest-path tools/katana-host-e2e/Cargo.toml --locked --test context_menu_input

# Advisory KLE/KUC precheck. It records KatanA #336 only as a downstream
# requirement and is not the final public-release evidence gate.
katana-parity-rc-check:
    {{CARGO}} run --locked -p katana-parity-check -- --mode rc

# Verify KLE pre-publication evidence. It never requires KatanA #336.
kle-release-parity-check:
    {{CARGO}} run --locked -p katana-parity-check -- --mode kle-release

# Verify every post-publication KatanA editor parity row has joined actual host evidence.
full-parity-check:
    {{CARGO}} run --locked -p katana-parity-check -- --mode downstream-full

# Backward-compatible name for the final, fail-closed parity gate.
katana-parity-check: kle-release-parity-check

# Run workspace tests
unit-test: diagnostic-probe-test isolated-runner-test
    set -euo pipefail; receipt_dir="$(mktemp -d "${KLE_D2_LOCAL_EVIDENCE_DIR:-${TMPDIR:-/tmp}}/kle-d2.XXXXXXXXXXXX")"; receipt_dir="$(cd "$receipt_dir" && pwd -P)"; python3 scripts/testing/d2_native_acceptance.py base-tests --jobs {{JOBS}} --receipt "$receipt_dir/receipt.json"

# Verify diagnostic protocol and authenticated definition boundaries
diagnostic-probe-test:
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts/diagnostics -p 'test_*.py' -v

# Check the registered test IDs and archived workflow contract before a full collection.
collector-contract-preflight: check-reviewed-references
    PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts/testing python3 -m unittest test_runner_platform_inventory.RunnerInventoryTests.test_current_repository_policy_covers_every_static_body test_d2_native_vtwo_proof.NativeProofTests.test_workflow_and_golden

# Verify invalid isolated-runner arguments without starting Docker.
isolated-runner-test: collector-contract-preflight
    PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts/testing python3 -m runner_platform.normal_unit

# Alias used by KML-style workflows
test: unit-test

# Run coverage as a required full-check gate
coverage:
    set -euo pipefail; receipt_dir="$(mktemp -d "${KLE_D2_LOCAL_EVIDENCE_DIR:-${TMPDIR:-/tmp}}/kle-d2.XXXXXXXXXXXX")"; receipt_dir="$(cd "$receipt_dir" && pwd -P)"; python3 scripts/testing/d2_native_acceptance.py coverage --jobs {{JOBS}} --fail-under-lines {{COVERAGE_MIN_LINES}} --receipt "$receipt_dir/receipt.json"

# Run the advisory RC-quality precheck during ordinary development. The required
# public-release gate is `release-check -> kle-release-parity-check`; KatanA #336
# remains a separate post-publication `downstream-full` gate.
check: governance-test fmt-check check-types lint unit-test ast-lint katana-authoring-oracle-check kuc-contract-check kuc-functional-release-check katana-interface-check katana-downstream-check storybook-motion-artifact-gate katana-parity-rc-check
    @echo "checks passed"

# Run every strict local gate before push. Three-OS source-closure artifacts are
# intentionally excluded because this push publishes the workflow that creates them.
pre-push-check: governance-test fmt-check check-types lint unit-test ast-lint katana-authoring-oracle-check kuc-contract-check katana-interface-check katana-downstream-check storybook-motion-artifact-gate
    python3 -B scripts/governance/cli.py verify-clean-worktree
    @echo "pre-push checks passed"

# Verify commit/ref/dependency policies and release cleanup using real local Git fixtures.
governance-test: collector-contract-preflight
    python3 -B -m unittest discover -s scripts/governance -p 'test_*.py' -v
    python3 -B scripts/governance/source_size.py

# Compatibility alias for the advisory precheck; it is not a release prerequisite.
kle-rc-check: check

import 'scripts/recipes/storybook.just'
import 'scripts/recipes/reference.just'
import 'scripts/recipes/release.just'
import 'scripts/recipes/maintenance.just'
