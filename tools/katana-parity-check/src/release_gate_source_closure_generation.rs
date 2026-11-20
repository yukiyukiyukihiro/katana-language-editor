use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_graph::{
    SourceClosureWorkflowDocument, SourceClosureWorkflowGraph,
};

pub(super) fn validate_reviewed_source_call(
    graph: &SourceClosureWorkflowGraph<'_>,
    document: SourceClosureWorkflowDocument,
) -> Result<(), String> {
    let reviewed = graph.job(document, "reviewed-source")?;
    ReleaseGateAudit::exact_trimmed_line(
        &reviewed,
        "uses: ./.github/workflows/source-closure-generation.yml",
    )
    .map(|_| ())
}

pub(super) fn validate_generation_outputs(generation: &[&str]) -> Result<(), String> {
    validate_workflow_call_outputs(generation)?;
    let assemble = ReleaseGateAudit::job_section(generation, "assemble-validate-materialize")?;
    for expected in [
        "artifact-id: ${{ steps.reviewed_upload.outputs.artifact-id }}",
        "artifact-digest: sha256:${{ steps.reviewed_upload.outputs.artifact-digest }}",
        "run-id: ${{ github.run_id }}",
        "attempt: ${{ github.run_attempt }}",
        "candidate: ${{ github.sha }}",
    ] {
        ReleaseGateAudit::exact_trimmed_line(assemble, expected)?;
    }
    Ok(())
}

pub(super) fn reject_generator_consumer_admission(generation: &[&str]) -> Result<(), String> {
    if generation
        .iter()
        .any(|line| line.contains("source-closure emit-consumer-plan"))
    {
        Err("source-closure generator must not require consumer-plan admission".to_string())
    } else {
        Ok(())
    }
}

fn validate_workflow_call_outputs(generation: &[&str]) -> Result<(), String> {
    let workflow_call = workflow_call_section(generation)?;
    for (name, value) in [
        (
            "artifact-id:",
            "value: ${{ jobs.assemble-validate-materialize.outputs.artifact-id }}",
        ),
        (
            "artifact-digest:",
            "value: ${{ jobs.assemble-validate-materialize.outputs.artifact-digest }}",
        ),
        (
            "run-id:",
            "value: ${{ jobs.assemble-validate-materialize.outputs.run-id }}",
        ),
        (
            "attempt:",
            "value: ${{ jobs.assemble-validate-materialize.outputs.attempt }}",
        ),
        (
            "candidate:",
            "value: ${{ jobs.assemble-validate-materialize.outputs.candidate }}",
        ),
    ] {
        ReleaseGateAudit::exact_trimmed_line(workflow_call, name)?;
        ReleaseGateAudit::exact_trimmed_line(workflow_call, value)?;
    }
    Ok(())
}

fn workflow_call_section<'lines, 'line>(
    lines: &'lines [&'line str],
) -> Result<&'lines [&'line str], String> {
    let start = lines
        .iter()
        .position(|line| line.trim() == "workflow_call:")
        .ok_or_else(|| "source-closure generation workflow is missing workflow_call".to_string())?;
    let end = lines
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, line)| line.trim() == "permissions:")
        .map(|(index, _)| index)
        .ok_or_else(|| {
            "source-closure generation workflow is missing permissions boundary".to_string()
        })?;
    Ok(&lines[start..end])
}
