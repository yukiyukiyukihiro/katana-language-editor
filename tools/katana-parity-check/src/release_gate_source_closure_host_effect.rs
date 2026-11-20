use crate::release_gate::ReleaseGateAudit;
#[path = "release_gate_source_closure_host_effect_execution.rs"]
mod execution;
use crate::release_gate_source_closure_generation::{
    validate_generation_outputs, validate_reviewed_source_call,
};
use crate::release_gate_source_closure_graph::{
    SourceClosureWorkflowDocument, SourceClosureWorkflowGraph,
};

impl ReleaseGateAudit {
    pub(crate) fn validate_source_closure_host_effect_contract(
        graph: &SourceClosureWorkflowGraph<'_>,
    ) -> Result<(), String> {
        let generation = graph.lines(SourceClosureWorkflowDocument::Generation);
        let workflow = graph.lines(SourceClosureWorkflowDocument::HostEffect);
        let host = graph.job(SourceClosureWorkflowDocument::HostEffect, "host-effect")?;
        let compare = graph.job(
            SourceClosureWorkflowDocument::HostEffect,
            "compare-profiles",
        )?;
        validate_generation_outputs(&generation)?;
        validate_reviewed_source_call(graph, SourceClosureWorkflowDocument::HostEffect)?;
        validate_host_effect_dependencies(&host, &compare)?;
        validate_host_effect_bindings(&host)?;
        validate_host_effect_checkouts(&host)?;
        validate_host_effect_commands(&workflow, &host, &compare)
    }
}

fn validate_host_effect_dependencies(host: &[&str], compare: &[&str]) -> Result<(), String> {
    ReleaseGateAudit::exact_trimmed_line(host, "needs: reviewed-source")?;
    ReleaseGateAudit::exact_trimmed_line(compare, "needs: host-effect")?;
    ReleaseGateAudit::exact_trimmed_line(host, "actions: read")?;
    reject_host_effect_fallbacks(host)?;
    reject_host_effect_fallbacks(compare)
}

fn validate_host_effect_bindings(host: &[&str]) -> Result<(), String> {
    for expected in [
        "KLE_SOURCE_ARTIFACT_ID: ${{ needs.reviewed-source.outputs.artifact-id }}",
        "KLE_SOURCE_ARTIFACT_DIGEST: ${{ needs.reviewed-source.outputs.artifact-digest }}",
        "KLE_SOURCE_RUN_ID: ${{ needs.reviewed-source.outputs.run-id }}",
        "KLE_SOURCE_ATTEMPT: ${{ needs.reviewed-source.outputs.attempt }}",
        "KLE_SOURCE_CANDIDATE: ${{ needs.reviewed-source.outputs.candidate }}",
        "- profile: linux",
        "- profile: macos",
        "- profile: windows",
    ] {
        ReleaseGateAudit::exact_trimmed_line(host, expected)
            .map_err(|error| format!("KLE Host Effect binding/matrix: {error}"))?;
    }
    Ok(())
}

fn validate_host_effect_checkouts(host: &[&str]) -> Result<(), String> {
    let checkout = ReleaseGateAudit::step_section(host, "Checkout KLE")?;
    ReleaseGateAudit::exact_trimmed_line(checkout, "ref: ${{ github.sha }}")?;
    ReleaseGateAudit::exact_trimmed_line(checkout, "persist-credentials: false").map(|_| ())
}

fn validate_host_effect_commands(
    workflow: &[&str],
    host: &[&str],
    compare: &[&str],
) -> Result<(), String> {
    reject_native_proof_substitution(host)?;
    execution::validate(workflow, host, compare)
}

fn reject_host_effect_fallbacks(lines: &[&str]) -> Result<(), String> {
    if lines.iter().map(|line| line.trim()).any(|line| {
        line.starts_with("continue-on-error:") || line.contains("|| true") || line == "if: always()"
    }) {
        Err("KLE Host Effect must fail closed".to_string())
    } else {
        Ok(())
    }
}

fn reject_native_proof_substitution(host: &[&str]) -> Result<(), String> {
    for forbidden in [
        "physical_open_workspace",
        "full-parity-check",
        "katana-native-e2e",
        "KATANA_PARITY_SOURCE_CLOSURE_ARTIFACT_DIR",
    ] {
        if host.iter().any(|line| line.contains(forbidden)) {
            return Err(format!(
                "KLE Host Effect must not substitute for native host proof: `{forbidden}`"
            ));
        }
    }
    Ok(())
}
#[cfg(test)]
#[path = "release_gate_source_closure_host_effect_shell_tests.rs"]
mod shell_tests;

#[cfg(test)]
mod threat_tests {
    use super::ReleaseGateAudit;
    use crate::release_gate_source_closure_test_graph::{
        WorkflowFixtureDocument, WorkflowGraphFixture,
    };

    #[test]
    fn host_effect_rejects_echo_only_capture_command() -> Result<(), String> {
        reject_nonexecuting_command("capture", "echo", "Capture host effect")
    }

    #[test]
    fn host_effect_rejects_comment_only_capture_command() -> Result<(), String> {
        reject_nonexecuting_command("capture", "#", "Capture host effect")
    }

    #[test]
    fn host_effect_rejects_echo_only_verify_command() -> Result<(), String> {
        reject_nonexecuting_command("verify", "echo", "Verify host effect")
    }

    #[test]
    fn host_effect_rejects_comment_only_verify_command() -> Result<(), String> {
        reject_nonexecuting_command("verify", "#", "Verify host effect")
    }

    #[test]
    fn host_effect_rejects_disabled_capture_step() -> Result<(), String> {
        reject_disabled_step("Capture host effect")
    }

    #[test]
    fn host_effect_rejects_disabled_verify_step() -> Result<(), String> {
        reject_disabled_step("Verify host effect")
    }

    #[test]
    fn host_effect_rejects_disabled_host_effect_job() -> Result<(), String> {
        reject_disabled_job("host-effect")
    }

    #[test]
    fn host_effect_rejects_disabled_compare_profiles_job() -> Result<(), String> {
        reject_disabled_job("compare-profiles")
    }

    fn reject_nonexecuting_command(mode: &str, prefix: &str, step: &str) -> Result<(), String> {
        let command = format!("python scripts/testing/kle_host_workflow_producer.py {mode}");
        let needle = format!("        run: {command}\n");
        let replacement = if prefix == "#" {
            format!("        run: |\n          # {command}\n")
        } else {
            format!("        run: {prefix} {command}\n")
        };
        assert_threat_rejected(&needle, &replacement, step)
    }

    fn reject_disabled_step(step: &str) -> Result<(), String> {
        let needle = format!("      - name: {step}\n");
        let replacement = format!("{needle}        if: false\n");
        assert_threat_rejected(&needle, &replacement, "KLE Host Effect")
    }

    fn reject_disabled_job(job: &str) -> Result<(), String> {
        let needle = format!("  {job}:\n");
        let replacement = format!("{needle}    if: false\n");
        assert_threat_rejected(&needle, &replacement, "KLE Host Effect")
    }

    fn assert_threat_rejected(
        needle: &str,
        replacement: &str,
        expected: &str,
    ) -> Result<(), String> {
        let mut fixture = WorkflowGraphFixture::active();
        fixture.assert_valid()?;
        ReleaseGateAudit::validate_source_closure_host_effect_contract(&fixture.graph())?;
        fixture.replace_expected(WorkflowFixtureDocument::HostEffect, needle, replacement, 1)?;
        match ReleaseGateAudit::validate_source_closure_host_effect_contract(&fixture.graph()) {
            Err(error) if error.contains(expected) => Ok(()),
            Err(error) => Err(format!("expected threat error {expected}, got {error}")),
            Ok(()) => Err(format!("Host Effect threat accepted for {needle:?}")),
        }
    }
}
