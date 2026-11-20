use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_graph::{
    SourceClosureWorkflowDocument, SourceClosureWorkflowGraph,
};

mod restrictions;

use restrictions::validate_native_job_restrictions;

const ASSEMBLED_ARTIFACT: &str =
    "source-closure-assembled-${{ github.run_id }}-${{ github.run_attempt }}";

impl ReleaseGateAudit {
    pub(crate) fn validate_source_closure_native_host_contract() -> Result<(), String> {
        let graph = SourceClosureWorkflowGraph::active();
        Self::validate_source_closure_workflow_graph(&graph)
    }

    pub(crate) fn validate_source_closure_workflow_graph(
        graph: &SourceClosureWorkflowGraph<'_>,
    ) -> Result<(), String> {
        Self::validate_source_closure_native_host_graph_contract(graph)?;
        Self::validate_source_closure_host_effect_contract(graph)
    }

    pub(crate) fn validate_source_closure_native_host_graph_contract(
        graph: &SourceClosureWorkflowGraph<'_>,
    ) -> Result<(), String> {
        let caller = graph.lines(SourceClosureWorkflowDocument::Consumer);
        let generation = graph.lines(SourceClosureWorkflowDocument::Generation);
        let joined = graph.job(
            SourceClosureWorkflowDocument::Consumer,
            "validate-joined-consumer",
        )?;
        let native = graph.job(SourceClosureWorkflowDocument::Consumer, "native-host-e2e")?;
        validate_native_job_invocation(&caller, &native)?;
        validate_native_source_evidence(graph, &generation, &native)?;
        validate_native_artifact_handoff(&generation, &joined, &native)?;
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
        "needs: [reviewed-source, validate-joined-consumer]",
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
    graph: &SourceClosureWorkflowGraph<'_>,
    assemble: &[&str],
    native: &[&str],
) -> Result<(), String> {
    ReleaseGateAudit::validate_source_closure_artifact_handoff_contract(graph)?;
    ReleaseGateAudit::validate_fixed_source_closure_katana_checkout(native)?;
    ReleaseGateAudit::validate_source_closure_assemble_input_contract(graph)?;
    ReleaseGateAudit::validate_source_closure_provenance_capture_contract(graph)?;
    crate::release_gate_native_host_steps::NativeHostStepAudit::validate_physical_test_step(
        native,
    )?;
    crate::release_gate_native_host_steps::NativeHostStepAudit::validate_full_editor_parity_gate_step(native)?;
    crate::release_gate_native_host_steps::NativeHostStepAudit::validate_collection_step(assemble)?;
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
