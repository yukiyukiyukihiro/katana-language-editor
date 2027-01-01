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

# Generate a deterministic partial Storybook motion artifact. This is not release evidence.
[script("bash")]
storybook-motion-artifact:
    set -euo pipefail
    output_dir={{quote(STORYBOOK_MOTION_ARTIFACT_OUTPUT)}}
    if test -z "$output_dir"; then
        mkdir -p target/acceptance
        output_dir="target/acceptance/kle-storybook-motion-artifact-$(date -u +%Y%m%dT%H%M%SZ)-$$"
    fi
    {{CARGO}} run --locked -p kle-storybook -- --motion-preflight --artifact-output "$output_dir"

# Verify the partial motion artifact generator. Full release evidence remains source-closure gated.
storybook-motion-artifact-gate:
    just storybook-motion-artifact
    {{CARGO}} test -p kle-storybook --locked storybook_motion_artifact_uses_the_exact_kuc_plan_without_idle_frames -- --test-threads=1
