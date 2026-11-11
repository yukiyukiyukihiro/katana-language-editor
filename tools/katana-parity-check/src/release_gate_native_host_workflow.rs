use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_sources::SOURCE_CLOSURE_WORKFLOW;

const ASSEMBLED_ARTIFACT: &str =
    "source-closure-assembled-${{ github.run_id }}-${{ github.run_attempt }}";

impl ReleaseGateAudit {
    pub(crate) fn validate_source_closure_native_host_contract() -> Result<(), String> {
        Self::validate_source_closure_native_host_contract_from_lines(
            &SOURCE_CLOSURE_WORKFLOW.lines().collect::<Vec<_>>(),
        )
    }

    pub(crate) fn validate_source_closure_native_host_contract_from_lines(
        lines: &[&str],
    ) -> Result<(), String> {
        let assemble = Self::job_section(lines, "assemble-validate-materialize")?;
        let joined = Self::job_section(lines, "validate-joined-consumer")?;
        let native = Self::job_section(lines, "native-host-e2e")?;
        validate_native_job_invocation(lines, native)?;
        validate_native_source_evidence(lines, assemble, native)?;
        validate_native_artifact_handoff(assemble, joined, native)?;
        Ok(())
    }
}

fn validate_native_job_invocation(lines: &[&str], native: &[&str]) -> Result<(), String> {
    if !lines.contains(&"  workflow_call:")
        || lines
            .iter()
            .filter(|line| line.trim() == "run_native_host_e2e:")
            .count()
            != 2
    {
        return Err(
            "source-closure must expose explicit native host E2E inputs for reusable and manual runs"
                .to_string(),
        );
    }
    ReleaseGateAudit::exact_trimmed_line(
        native,
        "needs: [assemble-validate-materialize, validate-joined-consumer]",
    )?;
    ReleaseGateAudit::exact_trimmed_line(
        native,
        "if: github.event_name == 'workflow_dispatch' && github.ref_protected && inputs.run_native_host_e2e == true",
    )?;
    ReleaseGateAudit::exact_trimmed_line(
        native,
        "runs-on: [self-hosted, macOS, katana-native-e2e]",
    )?;
    validate_native_job_restrictions(native)
}

fn validate_native_source_evidence(
    lines: &[&str],
    assemble: &[&str],
    native: &[&str],
) -> Result<(), String> {
    ReleaseGateAudit::validate_source_closure_artifact_handoff_contract(lines)?;
    ReleaseGateAudit::validate_fixed_source_closure_katana_checkout(native)?;
    ReleaseGateAudit::validate_source_closure_assemble_input_contract(lines)?;
    ReleaseGateAudit::validate_source_closure_provenance_capture_contract(lines)?;
    crate::release_gate_native_host_steps::NativeHostStepAudit::validate_physical_test_step(
        native,
    )?;
    crate::release_gate_native_host_steps::NativeHostStepAudit::validate_full_editor_parity_gate_step(native)?;
    crate::release_gate_native_host_steps::NativeHostStepAudit::validate_materialize_step(
        assemble,
    )?;
    crate::release_gate_generic_interaction_annotation_catalog::GenericInteractionAnnotationCatalogAudit::validate(assemble)?;
    ReleaseGateAudit::validate_source_closure_input_recipes()?;
    ReleaseGateAudit::validate_source_closure_materialize_recipe()
}

fn validate_native_artifact_handoff(
    assemble: &[&str],
    joined: &[&str],
    native: &[&str],
) -> Result<(), String> {
    let uploaded_artifact =
        artifact_name_in_named_step(joined, "Upload assembled source-closure evidence")?;
    let downloaded_artifact =
        artifact_name_in_named_step(native, "Download assembled source-closure evidence")?;
    if uploaded_artifact != ASSEMBLED_ARTIFACT || downloaded_artifact != ASSEMBLED_ARTIFACT {
        return Err(
            "source-closure native host E2E must consume the same attempt assembled artifact"
                .to_string(),
        );
    }
    crate::release_gate_native_host_steps::NativeHostStepAudit::validate_native_host_layout_handoff(
        assemble, native,
    )
}

fn artifact_name_in_named_step<'a>(
    lines: &'a [&'a str],
    step_name: &str,
) -> Result<&'a str, String> {
    ReleaseGateAudit::step_section(lines, step_name)?
        .iter()
        .find(|line| line.trim().starts_with("name:"))
        .map(|line| line.trim().trim_start_matches("name: "))
        .ok_or_else(|| format!("source-closure `{step_name}` step is missing an artifact name"))
}

fn validate_native_job_restrictions(lines: &[&str]) -> Result<(), String> {
    reject_forbidden_native_fragments(lines)?;
    reject_native_environment_inputs(lines)?;
    reject_unprotected_native_triggers(lines)?;
    require_protected_dispatch_condition(lines)
}

fn reject_forbidden_native_fragments(lines: &[&str]) -> Result<(), String> {
    const FORBIDDEN: &[&str] = &[
        "KATANA_OPEN_WORKSPACE_",
        "KATANA_WORKSPACE_PATH",
        "KATANA_TARGET_PATH",
        "KATANA_NATIVE_TARGET",
        "KATANA_PID",
        "KATANA_COORDINATE",
        "continue-on-error:",
        "if: always()",
        "if-no-files-found: ignore",
        "if-no-files-found: warn",
        "|| true",
        "|| echo",
        "|| exit",
        "; exit 0",
        "if: cancelled()",
        "if: false",
        "exit 0",
    ];
    if let Some((_, forbidden)) = lines
        .iter()
        .flat_map(|line| FORBIDDEN.iter().map(move |forbidden| (*line, *forbidden)))
        .find(|(line, forbidden)| line.contains(forbidden))
    {
        return Err(format!(
            "source-closure native host E2E contains forbidden control or fallback structure `{forbidden}`"
        ));
    }
    Ok(())
}

fn reject_native_environment_inputs(lines: &[&str]) -> Result<(), String> {
    if lines.iter().any(|line| {
        let trimmed = line.trim();
        trimmed == "env:" || trimmed.starts_with("env:")
    }) {
        return Err(
            "source-closure native host E2E must not receive environment-variable inputs"
                .to_string(),
        );
    }
    Ok(())
}

fn reject_unprotected_native_triggers(lines: &[&str]) -> Result<(), String> {
    if lines.iter().any(|line| {
        let trimmed = line.trim();
        (trimmed.starts_with("push:")
            || trimmed.starts_with("pull_request:")
            || trimmed.contains("github.event_name == 'push'")
            || trimmed.contains("github.event_name == 'pull_request'"))
            && !trimmed.contains("workflow_dispatch")
    }) {
        return Err(
            "source-closure native host E2E must be protected workflow_dispatch-only".to_string(),
        );
    }
    Ok(())
}

fn require_protected_dispatch_condition(lines: &[&str]) -> Result<(), String> {
    let if_lines = lines
        .iter()
        .filter(|line| line.trim_start().starts_with("if:"))
        .map(|line| line.trim())
        .collect::<Vec<_>>();
    if if_lines
        != [
            "if: github.event_name == 'workflow_dispatch' && github.ref_protected && inputs.run_native_host_e2e == true",
        ]
    {
        return Err(
            "source-closure native host E2E must have exactly one protected workflow_dispatch condition"
                .to_string(),
        );
    }
    Ok(())
}
