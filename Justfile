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
RELEASE_REPO := env_var_or_default("RELEASE_REPO", "HiroyukiFuruno/katana-language-editor")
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

# Check workspace type safety
check-types:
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

# Verify KUC-owned emoji, IME, measurement, and hit-test evidence.
storybook-emoji-check: storybook-emoji-evidence-check
    {{CARGO}} run --locked -p kle-storybook -- --contract-check

# Require the exact evidence checks to exist and pass before the live contract gate.
storybook-emoji-evidence-check:
    #!/usr/bin/env bash
    set -euo pipefail
    for name in \
        exact_star_evidence_requires_scalar_and_variation_selector \
        kuc_evidence_validator_requires_complete_shape \
        kuc_evidence_validator_rejects_invalid_ime_scalars \
        kuc_evidence_validator_rejects_target_only_and_invalid_star_hits; do
        test="consumer_artifact::consumer_artifact_tests::unicode_tests::$name"
        if ! {{CARGO_RAW}} test -j {{JOBS}} -p kle-storybook --bin kle-storybook --locked "$test" -- --exact --list | awk -v name="$test" '$0 == name ": test" { found++ } END { exit found != 1 }'; then
            printf 'Expected exactly one test named %s\n' "$test" >&2
            exit 1
        fi
        {{CARGO}} test -j {{JOBS}} -p kle-storybook --bin kle-storybook --locked "$test" -- --exact --test-threads=1
    done

# Diagnose saved functional-frame integrity only; this is not release acceptance.
functional-frame-integrity-check ARTIFACT_DIR:
    {{CARGO}} run --locked -p katana-parity-check -- source-closure validate-functional-frames --artifact-dir "{{ARTIFACT_DIR}}"

# Produce and fully validate all retained tab-group media evidence.
[script("bash")]
tab-group-media-evidence:
    set -euo pipefail
    prepare_args=()
    if test -n "${KLE_TAB_GROUP_EVIDENCE_DIR:-}"; then prepare_args+=(--collapse-dir "$KLE_TAB_GROUP_EVIDENCE_DIR"); fi
    if test -n "${KLE_TAB_GROUP_EXPANSION_EVIDENCE_DIR:-}"; then prepare_args+=(--expansion-dir "$KLE_TAB_GROUP_EXPANSION_EVIDENCE_DIR"); fi
    if test -n "${KLE_TAB_GROUP_CLEAR_ACTIVE_EVIDENCE_DIR:-}"; then prepare_args+=(--clear-active-dir "$KLE_TAB_GROUP_CLEAR_ACTIVE_EVIDENCE_DIR"); fi
    if test -n "${KLE_TAB_GROUP_OUTSIDE_ACTIVE_EVIDENCE_DIR:-}"; then prepare_args+=(--outside-active-dir "$KLE_TAB_GROUP_OUTSIDE_ACTIVE_EVIDENCE_DIR"); fi
    if test -n "${KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR:-}"; then prepare_args+=(--transfer-dir "$KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR"); fi
    if test -n "${KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR:-}"; then prepare_args+=(--ungroup-dir "$KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR"); fi
    if ! evidence_output="$(PYTHONUTF8=1 python3 scripts/testing/prepare_tab_group_media_evidence.py "${prepare_args[@]}")"; then
        printf '%s\n' 'Failed to prepare tab-group media evidence directories.' >&2
        exit 1
    fi
    test "$(printf '%s\n' "$evidence_output" | sed -n '$=')" -eq 6
    collapse_dir="$(printf '%s\n' "$evidence_output" | sed -n '1p')"
    expansion_dir="$(printf '%s\n' "$evidence_output" | sed -n '2p')"
    clear_active_dir="$(printf '%s\n' "$evidence_output" | sed -n '3p')"
    outside_active_dir="$(printf '%s\n' "$evidence_output" | sed -n '4p')"
    transfer_dir="$(printf '%s\n' "$evidence_output" | sed -n '5p')"
    ungroup_dir="$(printf '%s\n' "$evidence_output" | sed -n '6p')"
    test -n "$collapse_dir" -a -n "$expansion_dir" -a -n "$clear_active_dir" -a -n "$outside_active_dir" -a -n "$transfer_dir" -a -n "$ungroup_dir"
    export KLE_TAB_GROUP_EVIDENCE_DIR="$collapse_dir"
    export KLE_TAB_GROUP_EXPANSION_EVIDENCE_DIR="$expansion_dir"
    export KLE_TAB_GROUP_CLEAR_ACTIVE_EVIDENCE_DIR="$clear_active_dir"
    export KLE_TAB_GROUP_OUTSIDE_ACTIVE_EVIDENCE_DIR="$outside_active_dir"
    export KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR="$transfer_dir"
    export KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR="$ungroup_dir"
    if [[ "${OSTYPE:-}" == msys* ]]; then
        export MSYS2_ENV_CONV_EXCL="${MSYS2_ENV_CONV_EXCL:+$MSYS2_ENV_CONV_EXCL;}KLE_TAB_GROUP_EVIDENCE_DIR;KLE_TAB_GROUP_EXPANSION_EVIDENCE_DIR;KLE_TAB_GROUP_CLEAR_ACTIVE_EVIDENCE_DIR;KLE_TAB_GROUP_OUTSIDE_ACTIVE_EVIDENCE_DIR;KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR;KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR;KLE_TAB_GROUP_DOCUMENT_EVIDENCE_DIR"
        export MSYS2_ARG_CONV_EXCL="${MSYS2_ARG_CONV_EXCL:+$MSYS2_ARG_CONV_EXCL;}"'\\?\'
    fi
    for test_name in \
        collapse_click_media_and_settled_save_share_storybook_run \
        expansion_media::storybook_root_expansion_emits_three_stage_media_and_snapshots \
        clear_active_media::storybook_root_all_member_collapse_emits_clear_active_media \
        outside_active_media::storybook_root_collapse_preserves_outside_active_media \
        group_transfer_media::storybook_actual_cross_group_tab_drag_emits_three_stage_media \
        same_slot_ungroup_media::storybook_actual_same_slot_tab_drag_ungroups_and_emits_three_stage_media; do
        full_test="functional_input::frame::two_stage_tests::tab_group_media::${test_name}"
        if ! {{CARGO_RAW}} test -j {{JOBS}} -p kle-storybook --bin kle-storybook --locked "$full_test" -- --exact --list | awk -v name="$full_test" '$0 == name ": test" { found++ } END { exit found != 1 }'; then
            printf 'Expected exactly one tab-group media test named %s\n' "$full_test" >&2
            exit 1
        fi
        {{CARGO}} test -j {{JOBS}} -p kle-storybook --bin kle-storybook --locked "$full_test" -- --exact --test-threads=1
    done
    for artifact_dir in "$collapse_dir" "$expansion_dir" "$clear_active_dir" "$outside_active_dir" "$transfer_dir" "$ungroup_dir"; do
        {{CARGO}} run --locked -p katana-parity-check -- source-closure validate-functional-frames --artifact-dir "$artifact_dir"
        {{CARGO}} run --locked -p katana-parity-check -- source-closure functional-source-binding --artifact-dir "$artifact_dir" --operation emit
        {{CARGO}} run --locked -p katana-parity-check -- source-closure functional-source-binding --artifact-dir "$artifact_dir" --operation verify
    done
    if test -n "${KLE_TAB_GROUP_DOCUMENT_EVIDENCE_DIR:-}"; then
        PYTHONUTF8=1 python3 -B scripts/testing/host_effect_collapse_document.py "$collapse_dir" "$KLE_TAB_GROUP_DOCUMENT_EVIDENCE_DIR"
    fi

# Verify Storybook contract behavior and unsupported paths
storybook-contract-check:
    {{CARGO}} test -p kle-storybook --locked -- --test-threads=1

# 公開KUCを使うローカル機能シナリオをすべて検証する。
kuc-contract-check:
    {{CARGO}} run --locked -p kle-storybook -- --contract-preflight
    {{CARGO}} test -p kle-storybook --locked kuc -- --test-threads=1

# Verify actual KUC behavior required for functional editor publication.
kuc-functional-release-check:
    {{CARGO}} run --locked -p kle-kuc-contract-check

# Compare neutral Markdown transforms against the actual fixed KatanA implementation.
katana-authoring-oracle-check: katana-formatting-reference-check katana-locked-history-oracle-check
    CARGO_TARGET_DIR="{{KATANA_AUTHORING_ORACLE_TARGET}}" {{CARGO}} test --manifest-path tools/katana-authoring-oracle/Cargo.toml --locked

# Compare history with the selected compatible egui without the KatanA UI graph.
katana-history-oracle-check:
    CARGO_TARGET_DIR="{{KATANA_AUTHORING_ORACLE_TARGET}}" {{CARGO}} test --manifest-path tools/katana-authoring-oracle/history/Cargo.toml --locked

# Compare shared history scenarios with the fixed KatanA lock's egui family.
katana-locked-history-oracle-check:
    CARGO_TARGET_DIR="{{KATANA_AUTHORING_ORACLE_TARGET}}" {{CARGO}} test --manifest-path tools/katana-authoring-oracle/history-locked/Cargo.toml --locked

# Verify shared formatting fixtures with the actual fixed KML release.
katana-formatting-reference-check:
    CARGO_TARGET_DIR="{{KATANA_AUTHORING_ORACLE_TARGET}}" {{CARGO}} test --manifest-path tools/katana-authoring-oracle/formatting-reference/Cargo.toml --locked

# Verify a KatanA-style host can use only the neutral interface crate
katana-interface-check:
    {{CARGO}} check -p katana-interface-check --locked
    {{CARGO}} tree -p katana-interface-check --locked --edges normal > target/katana-interface-check-tree.txt
    ! grep -E 'katana-language-editor-egui|egui v' target/katana-interface-check-tree.txt

# Diagnostic-only compile/runtime check; not fixed-KatanA host evidence
katana-downstream-check:
    {{CARGO}} run --locked -p katana-downstream-check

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

# Diagnose requirement/source bindings without publishing release evidence.
source-requirement-binding-audit OUTPUT: require-katana-repo
    {{CARGO}} run --locked -p katana-parity-check -- source-closure audit-requirement-bindings --katana-repo "{{KATANA_REPO}}" --output "{{OUTPUT}}"

# Capture one native GitHub runner source-closure profile; no host override is accepted.
source-closure-capture-profile PROFILE_ID: require-katana-repo
    {{CARGO}} run --locked -p katana-parity-check -- source-closure capture-profile --profile-id "{{PROFILE_ID}}" --output-dir "{{SOURCE_CLOSURE_ROOT}}" --katana-repo "{{KATANA_REPO}}" --run-id "{{SOURCE_CLOSURE_RUN_ID}}"

# Capture read-only KatanA/KUC/KLE provenance after all profile artifacts exist.
source-closure-capture-provenance: require-katana-repo
    {{CARGO}} fetch --locked --manifest-path "{{KATANA_REPO}}/Cargo.toml"
    {{CARGO}} run --locked -p katana-parity-check -- source-closure capture-provenance --output-dir "{{SOURCE_CLOSURE_ROOT}}" --katana-repo "{{KATANA_REPO}}" --kle-repo "{{REPO_ROOT}}" --kuc-repo "{{KUC_REPO}}" --user-input "{{REPO_ROOT}}/docs/v0-1-0-user-mandated-leaves.json" --generator-schema "{{REPO_ROOT}}/docs/v0-1-0-parity-manifest-schema.md" --source-universe "{{REPO_ROOT}}/docs/v0-1-0-katana-editor-source-universe.md" --requirement-source-aliases "{{REPO_ROOT}}/docs/v0-1-0-editor-requirement-source-aliases.json" --run-id "{{SOURCE_CLOSURE_RUN_ID}}"

# Assemble one canonical input from all three profiles and the same-run provenance.
source-closure-assemble-input: require-katana-repo
    SOURCE_CLOSURE_RUN_ID="{{SOURCE_CLOSURE_RUN_ID}}" {{CARGO}} run --locked -p katana-parity-check -- source-closure assemble-input --output-dir "{{SOURCE_CLOSURE_ROOT}}" --seed-manifest "{{REPO_ROOT}}/docs/v0-1-0-source-closure-roots.json" --source-universe "{{REPO_ROOT}}/docs/v0-1-0-katana-editor-source-universe.md" --katana-repo "{{KATANA_REPO}}"

# Validate raw evidence, fixed revision, tree and profile matrix before materialization.
source-closure-validate-input:
    {{CARGO}} run --locked -p katana-parity-check -- source-closure validate-input --input "{{SOURCE_CLOSURE_INPUT}}"

# Materialize only a loader-verified SourceClosureInput.
source-closure-materialize: require-katana-repo
    {{CARGO}} run --locked -p katana-parity-check -- source-closure materialize-closure --input "{{SOURCE_CLOSURE_INPUT}}" --katana-repo "{{KATANA_REPO}}" --canonical-root "artifacts"

# Emit, produce, and validate one consumer artifact from immutable source-closure inputs.
source-closure-consumer-profile SOURCE_ARTIFACTS MAPPING PROFILE_ID PLAN OUTPUT:
    test -n {{quote(SOURCE_CLOSURE_RUN_ID)}} || { printf '%s\n' 'SOURCE_CLOSURE_RUN_ID is required.' >&2; exit 2; }
    {{CARGO}} run --locked -p katana-parity-check -- source-closure emit-consumer-plan --input {{quote(SOURCE_ARTIFACTS + "/leaf-manifest.json")}} --source-closure {{quote(SOURCE_ARTIFACTS + "/source-closure.json")}} --branches {{quote(SOURCE_ARTIFACTS + "/branch-catalog.json")}} --mapping {{quote(MAPPING)}} --profile-id {{quote(PROFILE_ID)}} --run-id {{quote(SOURCE_CLOSURE_RUN_ID)}} --output {{quote(PLAN)}}
    {{CARGO}} run --locked -p kle-storybook -- --consumer-artifact-plan --consumer-plan-input {{quote(PLAN)}} --artifact-output {{quote(OUTPUT)}}
    {{CARGO}} run --locked -p katana-parity-check -- source-closure validate-consumer-artifact --input {{quote(SOURCE_ARTIFACTS + "/leaf-manifest.json")}} --source-closure {{quote(SOURCE_ARTIFACTS + "/source-closure.json")}} --branches {{quote(SOURCE_ARTIFACTS + "/branch-catalog.json")}} --mapping {{quote(MAPPING)}} --profile-id {{quote(PROFILE_ID)}} --run-id {{quote(SOURCE_CLOSURE_RUN_ID)}} --artifact-dir {{quote(OUTPUT)}}

# Join three validated consumer artifacts from the same immutable source-closure inputs.
source-closure-consumer-join SOURCE_ARTIFACTS MAPPING MACOS WINDOWS LINUX OUTPUT:
    test -n {{quote(SOURCE_CLOSURE_RUN_ID)}} || { printf '%s\n' 'SOURCE_CLOSURE_RUN_ID is required.' >&2; exit 2; }
    {{CARGO}} run --locked -p katana-parity-check -- source-closure join-consumer-artifacts --input {{quote(SOURCE_ARTIFACTS + "/leaf-manifest.json")}} --source-closure {{quote(SOURCE_ARTIFACTS + "/source-closure.json")}} --branches {{quote(SOURCE_ARTIFACTS + "/branch-catalog.json")}} --mapping {{quote(MAPPING)}} --run-id {{quote(SOURCE_CLOSURE_RUN_ID)}} --macos-artifact {{quote(MACOS)}} --windows-artifact {{quote(WINDOWS)}} --linux-artifact {{quote(LINUX)}} --output-dir {{quote(OUTPUT)}}

# Verify the actual KatanA repo has the KLE-backed downstream adapter wired and passing
katana-repo-adapter-check: require-katana-repo
    {{CARGO}} run --locked -p katana-repo-adapter-check -- --repo "{{KATANA_REPO}}"
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui toolbar_popup -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_kle_downstream_adapter -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_kle_downstream_adapter::kle_kuc_text_area_ime_commit_star_reaches_real_katana_buffer -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_ui::editor_context_menu_authoring_heading1_updates_editor_state_via_real_ui_routing -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_ui::editor_context_menu_save_button_persists_editor_buffer_state -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_ui::editor_context_menu_format_button_updates_formatted_markdown_buffer -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_kle_downstream_adapter::kle_document_search_markdown_aware_matches_and_refreshes_via_kle_adapter -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_navigation -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_ui::editor_select_and_jump -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_view_modes -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_toggle_view_modes -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_layout_persistence -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_kle_downstream_adapter::kle_event_action_stream_updates_real_katana_editor_state -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_ui::test_integration_editor_line_numbers_visibility -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_ui::input_assist_code_block_button_updates_editor_buffer -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_ui::code_block_kind_menu_closes_when_editor_is_clicked -- --nocapture
    cd "{{KATANA_REPO}}" && {{RTK_CMD}}cargo test -p katana-ui --test ui_integration_parallel editor_ui::editor_scroll_sync -- --nocapture

# Verify KatanA can build against the released KLE git tag without mutating the KatanA worktree
katana-tag-dependency-check: require-katana-repo
    bash scripts/release/verify-katana-tag-dependency.sh "{{VERSION}}" "{{KATANA_REPO}}" "{{KUC_REPO}}" "https://github.com/{{RELEASE_REPO}}"

# Prepare a post-release KDV preset follow-up issue draft without mutating KDV
kdv-preset-followup:
    bash scripts/release/prepare-kdv-preset-followup.sh "{{VERSION}}" "{{KDV_REPO}}"

# Verify the KDV preset follow-up issue state without mutating KDV
kdv-preset-followup-audit:
    KDV_REPO="{{KDV_REPO}}" KDV_REPO_NAME="{{KDV_REPO_NAME}}" bash scripts/release/verify-kdv-preset-followup.sh "{{VERSION}}"

# Verify the public release is externally complete without mutating repositories
release-completion-audit:
    RELEASE_REPO="{{RELEASE_REPO}}" bash scripts/release/verify-release-completion.sh "{{VERSION}}"

# List all current public release blockers without mutating repositories
release-blocker-audit:
    RELEASE_REPO="{{RELEASE_REPO}}" bash scripts/release/verify-release-blockers.sh "{{VERSION}}"

# Generate a deterministic partial Storybook motion artifact. This is not release evidence.
storybook-motion-artifact:
    output_dir="{{STORYBOOK_MOTION_ARTIFACT_OUTPUT}}"; if test -z "$output_dir"; then output_dir="target/acceptance/kle-storybook-motion-artifact-$(date -u +%Y%m%dT%H%M%SZ)-$$"; fi; {{CARGO}} run --locked -p kle-storybook -- --motion-preflight --artifact-output "$output_dir"

# Verify the partial motion artifact generator. Full release evidence remains source-closure gated.
storybook-motion-artifact-gate:
    just storybook-motion-artifact
    {{CARGO}} test -p kle-storybook --locked storybook_motion_artifact_uses_the_exact_kuc_plan_without_idle_frames -- --test-threads=1

# Run workspace tests
unit-test: diagnostic-probe-test isolated-runner-test
    set -euo pipefail; receipt_dir="$(mktemp -d "${KLE_D2_LOCAL_EVIDENCE_DIR:-${TMPDIR:-/tmp}}/kle-d2.XXXXXXXXXXXX")"; receipt_dir="$(cd "$receipt_dir" && pwd -P)"; python3 scripts/testing/d2_native_acceptance.py base-tests --jobs {{JOBS}} --receipt "$receipt_dir/receipt.json"

# Verify diagnostic protocol and authenticated definition boundaries
diagnostic-probe-test:
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts/diagnostics -p 'test_*.py' -v

# Check the registered test IDs and archived workflow contract before a full collection.
collector-contract-preflight:
    PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts/testing python3 -m unittest test_runner_platform_inventory.RunnerInventoryTests.test_current_repository_policy_covers_every_static_body test_d2_native_vtwo_proof.NativeProofTests.test_workflow_and_golden

# Verify invalid isolated-runner arguments without starting Docker.
isolated-runner-test: collector-contract-preflight
    PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts/testing python3 -m runner_platform.normal_unit

# Run the local parity suite only after source-bound replays of prior failures.
parity-verify-local:
    env CARGO_BUILD_JOBS=1 JOBS=1 RUSTFLAGS=-Dwarnings nice -n 19 just --justfile ../Justfile --working-directory .. rust-verify "{{justfile_directory()}}" rtk proxy python3 -B scripts/diagnostics/parity_run.py run

# Show the last local parity phase and the pending exact replays without building.
parity-verify-status:
    python3 -B scripts/diagnostics/parity_run.py status

# Replay the retained Storybook failures on the current source and lockfile.
kuc-upgrade-replay OUTPUT:
    env CARGO_BUILD_JOBS=1 RUSTFLAGS=-Dwarnings nice -n 19 just --justfile ../Justfile --working-directory .. rust-verify "{{justfile_directory()}}" rtk proxy python3 -B scripts/diagnostics/kuc_upgrade_replay.py "{{OUTPUT}}"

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

# Inspect KLE-only runner availability without registering or scheduling anything.
native-ime-runner-admission:
    python3 -B scripts/testing/native_ime_runner_admission.py

# Install the configured hooks without bypassing existing strict checks.
hooks-install:
    lefthook install

# Run the unchanged full unit-test gate inside an isolated Linux container.
unit-test-isolated:
    bash scripts/testing/run-isolated-linux.sh unit

# Run the unchanged full pre-push gate inside an isolated Linux container.
pre-push-check-isolated:
    bash scripts/testing/run-isolated-linux.sh pre-push

# Synchronize the clean local default and remove only verified published release branches.
release-cleanup-local:
    bash scripts/governance/release-cleanup.sh local --tag "{{VERSION}}"

# Delete only origin release branches already contained in the verified published release.
release-cleanup-remote:
    bash scripts/governance/release-cleanup.sh remote --tag "{{VERSION}}"

# Compatibility alias for the advisory precheck; it is not a release prerequisite.
kle-rc-check: check

# Sweep old build artifacts locally (older than 7 days)
sweep:
    @bash scripts/testing/isolated-linux/target-maintenance.sh sweep {{CARGO}}

# Remove build artifacts
clean:
    bash scripts/testing/isolated-linux/target-maintenance.sh clean {{CARGO}}

# Update dependency crates to latest compatible versions
update-safe:
    {{RTK_CMD}}cargo update

# Upgrade all compatible dependency requirements, then update Cargo.lock
update:
    {{RTK_CMD}}cargo upgrade --compatible allow --incompatible ignore
    {{RTK_CMD}}cargo update

# Verify VERSION follows the published release line
release-target-check:
    bash scripts/release/verify-version.sh "{{VERSION}}"
    python3 scripts/release/verify-release-target.py --target-version "{{VERSION}}" --repo "{{RELEASE_REPO}}"

# Verify both publishable packages include the repository LICENSE unchanged.
release-package-license-check:
    set -o pipefail; \
    for package in katana-language-editor katana-language-editor-egui; do \
        package_dir="crates/$package"; \
        if ! cmp -s LICENSE "$package_dir/LICENSE"; then \
            printf 'package %s LICENSE is missing or differs from the repository LICENSE\n' "$package" >&2; \
            exit 1; \
        fi; \
        if ! {{CARGO_RAW}} package -p "$package" --locked --allow-dirty --list | awk '$0 == "LICENSE" { found++ } END { exit found != 1 }'; then \
            printf 'package %s does not contain exactly one LICENSE entry\n' "$package" >&2; \
            exit 1; \
        fi; \
    done

# Verify package metadata and dry-run the first publishable crate
release-verify: check coverage release-package-license-check
    bash scripts/release/verify-version.sh "{{VERSION}}"
    bash scripts/release/verify-internal-dependencies.sh "{{VERSION}}"
    {{CARGO}} package -p katana-language-editor -p katana-language-editor-egui --locked --allow-dirty
    {{CARGO}} publish -p katana-language-editor --dry-run --locked --allow-dirty

# Run every release prerequisite that does not require the separately generated
# three-OS source-closure artifact.
release-preflight-check: release-target-check pre-push-check coverage release-package-license-check
    bash scripts/release/verify-version.sh "{{VERSION}}"
    bash scripts/release/verify-internal-dependencies.sh "{{VERSION}}"
    {{CARGO}} package -p katana-language-editor -p katana-language-editor-egui --locked --allow-dirty
    {{CARGO}} publish -p katana-language-editor --dry-run --locked --allow-dirty
    bash scripts/release/assert-crates-not-published.sh "{{VERSION}}"

# release-check の coverage/package 実行後に生成物を解放する
release-check-clean-generated-artifacts:
    {{CARGO}} clean
    for target_dir in target/llvm-cov-target tools/katana-interface-check/target tools/katana-downstream-check/target tools/katana-parity-check/target tools/kle-storybook/target; do \
        if test -f "$target_dir/CACHEDIR.TAG" && test "$(sed -n '1p' "$target_dir/CACHEDIR.TAG")" = "Signature: 8a477f597d28d172789f06886806bc55"; then \
            {{CARGO}} clean --target-dir "$target_dir"; \
        else \
            printf 'skip unsafe or absent Cargo target: %s\n' "$target_dir"; \
        fi; \
    done

# Verify release branch readiness before merging
release-check: release-target-check release-check-clean-generated-artifacts
    just d2-native-receipt-check
    just release-verify
    just kle-release-parity-check
    RELEASE_REPO="{{RELEASE_REPO}}" bash scripts/release/assert-release-publication-state.sh "{{VERSION}}"

# Show recent Release workflow runs
release-status:
    gh run list --repo {{RELEASE_REPO}} --workflow Release --limit 5

# Require current-run remote proof only at the formal publication gate.
d2-native-receipt-check:
    test -n "{{D2_NATIVE_RECEIPT}}"
    python3 scripts/testing/d2_native_acceptance.py verify-receipt --receipt "{{D2_NATIVE_RECEIPT}}" --run-id "${GITHUB_RUN_ID:?current GitHub run required}" --run-attempt "${GITHUB_RUN_ATTEMPT:?current GitHub attempt required}" --expected-sha "$(git rev-parse HEAD)"
