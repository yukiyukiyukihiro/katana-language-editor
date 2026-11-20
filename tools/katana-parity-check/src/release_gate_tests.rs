use crate::release_gate::ReleaseGateAudit;

#[path = "release_gate_kle_tests.rs"]
mod kle;
mod source_closure;

pub(super) fn assert_error_contains(
    result: Result<(), String>,
    expected: &str,
) -> Result<(), String> {
    match result {
        Ok(()) => Err(format!("expected error containing {expected}, got Ok")),
        Err(error) if error.contains(expected) => Ok(()),
        Err(error) => Err(format!("expected error containing {expected}, got {error}")),
    }
}

#[test]
fn source_closure_native_host_contract_is_present() -> Result<(), String> {
    source_closure::source_closure_native_host_contract_is_present()
}

#[test]
fn source_closure_native_host_contract_rejects_unsupported_collection_option() -> Result<(), String>
{
    source_closure::source_closure_native_host_contract_rejects_unsupported_collection_option()
}

#[test]
fn source_closure_native_host_contract_rejects_early_publication() -> Result<(), String> {
    source_closure::source_closure_native_host_contract_rejects_early_publication()
}

#[test]
fn source_closure_join_rejects_a_noncanonical_output_directory() -> Result<(), String> {
    source_closure::source_closure_join_rejects_a_noncanonical_output_directory()
}

#[test]
fn source_closure_materialize_recipe_rejects_unsupported_option() -> Result<(), String> {
    source_closure::source_closure_materialize_recipe_rejects_unsupported_option()
}

#[test]
fn source_closure_native_host_contract_rejects_push_execution() -> Result<(), String> {
    source_closure::source_closure_native_host_contract_rejects_push_execution()
}

#[test]
fn source_closure_native_host_contract_rejects_raw_control_env() -> Result<(), String> {
    source_closure::source_closure_native_host_contract_rejects_raw_control_env()
}

#[test]
fn source_closure_native_host_contract_rejects_fallback() -> Result<(), String> {
    source_closure::source_closure_native_host_contract_rejects_fallback()
}

#[test]
fn source_closure_native_host_contract_rejects_missing_full_editor_parity_gate()
-> Result<(), String> {
    source_closure::source_closure_native_host_contract_rejects_missing_full_editor_parity_gate()
}

#[test]
fn source_closure_native_host_contract_rejects_native_job_push_trigger() -> Result<(), String> {
    source_closure::source_closure_native_host_contract_rejects_native_job_push_trigger()
}

#[test]
fn source_closure_native_host_contract_rejects_native_job_environment_input() -> Result<(), String>
{
    source_closure::source_closure_native_host_contract_rejects_native_job_environment_input()
}

#[test]
fn source_closure_native_host_contract_rejects_duplicate_native_job() -> Result<(), String> {
    source_closure::source_closure_native_host_contract_rejects_duplicate_native_job()
}

#[test]
fn justfile_keeps_release_check_independent_of_downstream_adapters() -> Result<(), String> {
    ReleaseGateAudit::validate()
}

#[test]
fn release_check_runs_kle_verification_after_cleanup_definition() -> Result<(), String> {
    ReleaseGateAudit::validate_release_check_ordering()
}

#[test]
fn release_cleanup_only_cleans_cargo_tagged_targets() -> Result<(), String> {
    let justfile = crate::release_gate_sources::JUSTFILE;
    if !justfile.contains("release-check-clean-generated-artifacts:")
        || !justfile.contains("CACHEDIR.TAG")
        || !justfile.contains("Signature: 8a477f597d28d172789f06886806bc55")
    {
        return Err("release cleanup must verify Cargo's CACHEDIR.TAG signature".to_string());
    }
    if justfile.contains("{{CARGO}} clean --target-dir tools/kle-storybook/target") {
        return Err(
            "release cleanup must not unconditionally clean a target directory".to_string(),
        );
    }
    Ok(())
}

#[test]
fn release_workflow_runs_post_publish_completion_audits() -> Result<(), String> {
    ReleaseGateAudit::validate_release_workflow_ordering()
}

#[test]
fn release_workflow_manual_guard_fails_when_publish_false_can_continue() -> Result<(), String> {
    let lines = [
        "      publish_crates:",
        "        default: false",
        "      - name: Reject partial manual release",
        "        if: github.event_name == 'workflow_dispatch'",
        "      - name: Release check",
    ];
    let result = ReleaseGateAudit::validate_release_workflow_manual_guard_from_lines(&lines);
    assert_error_contains(result, "default")
}

#[test]
fn release_dependency_graph_includes_expected_tasks() -> Result<(), String> {
    ReleaseGateAudit::validate_release_dependency_graph_ordering()
}

#[test]
fn pre_push_gate_keeps_all_local_checks_and_defers_only_three_os_artifacts() -> Result<(), String> {
    ReleaseGateAudit::validate_pre_push_gate()
}

#[test]
fn release_completion_audit_is_read_only() -> Result<(), String> {
    ReleaseGateAudit::validate_completion_audit_is_read_only()
}

#[test]
fn release_docs_preserve_completion_boundary() -> Result<(), String> {
    ReleaseGateAudit::validate_release_docs_completion_boundary()
}

#[test]
fn release_dependency_graph_fails_when_release_check_depends_on_release_verify()
-> Result<(), String> {
    let lines = [
        "katana-repo-adapter-check:",
        "check: fmt-check check-types",
        "release-verify: check coverage",
        "release-check: release-target-check release-verify release-check-clean-generated-artifacts",
    ];
    let result = ReleaseGateAudit::validate_release_dependency_graph_from_lines(&lines);
    assert_error_contains(result, "not as a dependency")
}

#[test]
fn release_dependency_graph_rejects_downstream_katana_adapter_dependency() -> Result<(), String> {
    let lines = [
        "katana-repo-adapter-check:",
        "check: fmt-check check-types kuc-contract-check katana-interface-check katana-downstream-check storybook-motion-artifact-gate katana-parity-check",
        "release-verify: check coverage",
        "release-check: release-target-check release-check-clean-generated-artifacts katana-repo-adapter-check",
    ];
    let result = ReleaseGateAudit::validate_release_dependency_graph_from_lines(&lines);
    assert_error_contains(result, "downstream KatanA adapter")
}

#[test]
fn release_check_rejects_downstream_adapter_invocation() -> Result<(), String> {
    let lines = [
        "release-check: release-target-check release-check-clean-generated-artifacts",
        "    just release-verify",
        "    just KATANA_REPO=\"{{KATANA_REPO}}\" katana-repo-adapter-check",
    ];
    let result = ReleaseGateAudit::validate_release_check_ordering_from_lines(&lines);
    assert_error_contains(result, "downstream KatanA adapter")
}

#[test]
fn release_dependency_graph_fails_when_release_verify_lacks_check_or_coverage() -> Result<(), String>
{
    let lines = [
        "katana-repo-adapter-check:",
        "check: fmt-check check-types kuc-contract-check katana-interface-check katana-downstream-check storybook-motion-artifact-gate katana-parity-check",
        "release-verify: check",
        "release-check: release-target-check release-check-clean-generated-artifacts",
    ];
    let result = ReleaseGateAudit::validate_release_dependency_graph_from_lines(&lines);
    assert_error_contains(result, "coverage")
}

#[test]
fn release_dependency_graph_fails_when_check_lacks_required_kle_release_tasks() -> Result<(), String>
{
    let lines = [
        "katana-repo-adapter-check:",
        "check: fmt-check check-types lint unit-test",
        "release-verify: check coverage",
        "release-check: release-target-check release-check-clean-generated-artifacts",
    ];
    let result = ReleaseGateAudit::validate_release_dependency_graph_from_lines(&lines);
    assert_error_contains(result, "kuc-contract-check")
}

#[test]
fn release_completion_audit_read_only_fails_on_mutating_commands() -> Result<(), String> {
    let lines = [
        "gh issue list --repo owner/repo --state open",
        "gh issue edit 1 --repo owner/repo --body-file bad.md",
    ];
    let result = ReleaseGateAudit::validate_completion_audit_read_only_from_lines(&lines);
    assert_error_contains(result, "read-only")
}
