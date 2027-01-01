use super::assert_error_contains;
use crate::release_gate::ReleaseGateAudit;

#[test]
fn justfile_keeps_kle_motion_and_ast_boundary_gates() -> Result<(), String> {
    ReleaseGateAudit::validate_kle_release_gate()
}

#[test]
fn kle_release_gate_rejects_the_stale_motion_test() -> Result<(), String> {
    let anchor =
        "storybook_motion_artifact_uses_the_exact_kuc_plan_without_idle_frames -- --test-threads=1";
    if !crate::release_gate_sources::JUSTFILE.contains(anchor) {
        return Err("Justfile motion test mutation anchor is missing".to_string());
    }
    let lines = crate::release_gate_sources::JUSTFILE
        .replace(anchor, "motion_artifact -- --test-threads=1");
    let lines = lines.lines().collect::<Vec<_>>();
    let result = ReleaseGateAudit::validate_kle_release_gate_from_lines(&lines);
    assert_error_contains(
        result,
        "storybook_motion_artifact_uses_the_exact_kuc_plan_without_idle_frames",
    )
}

#[test]
fn kle_release_gate_requires_the_current_ast_workspace_boundary_test() -> Result<(), String> {
    let anchor = " ast_linter_workspace_rules --locked --";
    if !crate::release_gate_sources::JUSTFILE.contains(anchor) {
        return Err("Justfile AST workspace boundary mutation anchor is missing".to_string());
    }
    let lines = crate::release_gate_sources::JUSTFILE
        .replace(anchor, " ast_linter_removed_boundary_test --locked --");
    let lines = lines.lines().collect::<Vec<_>>();
    let result = ReleaseGateAudit::validate_kle_release_gate_from_lines(&lines);
    assert_error_contains(result, "ast_linter_workspace_rules")
}

#[test]
fn kle_release_gate_rejects_a_narrowed_ast_linter_command() -> Result<(), String> {
    let anchor = " ast_linter --locked -- --nocapture";
    if !crate::release_gate_sources::JUSTFILE.contains(anchor) {
        return Err("Justfile AST linter mutation anchor is missing".to_string());
    }
    let lines = crate::release_gate_sources::JUSTFILE.replace(
        anchor,
        " ast_linter ast_linter_kal_standard_rules_are_clean --locked -- --nocapture",
    );
    let lines = lines.lines().collect::<Vec<_>>();
    let result = ReleaseGateAudit::validate_kle_release_gate_from_lines(&lines);
    assert_error_contains(result, "ast_linter --locked -- --nocapture")
}

#[test]
fn kle_release_gate_rejects_ast_commands_without_locked() -> Result<(), String> {
    for (anchor, replacement, expected) in [
        (
            " ast_linter --locked -- --nocapture",
            " ast_linter -- --nocapture",
            "ast_linter --locked -- --nocapture",
        ),
        (
            " ast_linter_workspace_rules --locked --",
            " ast_linter_workspace_rules --",
            "ast_linter_workspace_rules --locked --",
        ),
    ] {
        if !crate::release_gate_sources::JUSTFILE.contains(anchor) {
            return Err(format!(
                "Justfile AST --locked mutation anchor is missing: {anchor}"
            ));
        }
        let mutated = crate::release_gate_sources::JUSTFILE.replace(anchor, replacement);
        let lines = mutated.lines().collect::<Vec<_>>();
        let result = ReleaseGateAudit::validate_kle_release_gate_from_lines(&lines);
        assert_error_contains(result, expected)?;
    }
    Ok(())
}

#[test]
fn preflight_rejects_component_diagnostics_as_a_substitute() -> Result<(), String> {
    for (required, diagnostic) in [
        ("mkdir -p target/acceptance", "mkdir -p target/other"),
        ("just storybook-motion-artifact\n", "true\n"),
        ("{{quote(STORYBOOK_MOTION_ARTIFACT_OUTPUT)}}", "old"),
        ("--contract-preflight", "--component-diagnostic-check"),
        ("--motion-preflight", "--component-diagnostic-motion"),
    ] {
        let fixture = crate::release_gate_sources::JUSTFILE;
        if !fixture.contains(required) {
            return Err(format!("preflight mutation anchor missing: {required}"));
        }
        let mutated = fixture.replace(required, diagnostic);
        let lines = mutated.lines().collect::<Vec<_>>();
        assert_error_contains(
            ReleaseGateAudit::validate_kle_release_gate_from_lines(&lines),
            required,
        )?;
    }
    Ok(())
}
