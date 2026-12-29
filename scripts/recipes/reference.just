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
