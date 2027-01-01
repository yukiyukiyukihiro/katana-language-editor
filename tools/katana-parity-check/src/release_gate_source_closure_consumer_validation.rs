use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_consumer_join::{validate_commands, validate_join_order};
use crate::release_gate_source_closure_generation::{
    reject_generator_consumer_admission, validate_generation_outputs, validate_reviewed_source_call,
};
use crate::release_gate_source_closure_graph::{
    SourceClosureWorkflowDocument, SourceClosureWorkflowGraph,
};

pub(super) fn validate_generator_contract(generation: &[&str]) -> Result<(), String> {
    validate_capture_attempt(generation)?;
    validate_generation_outputs(generation)?;
    reject_generator_consumer_admission(generation)
}

fn validate_capture_attempt(generation: &[&str]) -> Result<(), String> {
    const ATTEMPT: &str = "${{ github.run_id }}-${{ github.run_attempt }}";
    let capture = ReleaseGateAudit::job_section(generation, "capture-profile")?;
    let assemble = ReleaseGateAudit::job_section(generation, "assemble-validate-materialize")?;
    let upload = ReleaseGateAudit::step_section(capture, "Upload profile artifact")?;
    ReleaseGateAudit::exact_trimmed_line(
        upload,
        &format!("name: source-closure-profile-${{{{ matrix.profile }}}}-{ATTEMPT}"),
    )?;
    for (label, profile) in [
        ("macOS", "macos-latest"),
        ("Windows", "windows-latest"),
        ("Linux", "ubuntu-latest"),
    ] {
        let step = ReleaseGateAudit::step_section(
            assemble,
            &format!("Download {label} native profile artifact"),
        )?;
        ReleaseGateAudit::exact_trimmed_line(
            step,
            &format!("name: source-closure-profile-{profile}-{ATTEMPT}"),
        )?;
    }
    Ok(())
}

pub(super) fn validate_dependencies(producer: &[&str], joined: &[&str]) -> Result<(), String> {
    for (job, section) in [("producer", producer), ("join", joined)] {
        if section.iter().map(|line| line.trim()).any(|line| {
            line.starts_with("if:")
                || line.starts_with("continue-on-error:")
                || line.contains("|| true")
        }) {
            return Err(format!("source-closure consumer {job} must fail closed"));
        }
    }
    ReleaseGateAudit::exact_trimmed_line(producer, "needs: reviewed-source")?;
    ReleaseGateAudit::exact_trimmed_line(producer, "runs-on: ${{ matrix.profile }}")?;
    ReleaseGateAudit::exact_trimmed_line(
        producer,
        "profile: [macos-latest, windows-latest, ubuntu-latest]",
    )?;
    ReleaseGateAudit::exact_trimmed_line(
        joined,
        "needs: [reviewed-source, produce-consumer-profile]",
    )?;
    let producer_step =
        ReleaseGateAudit::step_section(producer, "Produce validated consumer profile")?;
    ReleaseGateAudit::exact_trimmed_line(
        producer_step,
        "uses: ./katana-language-editor/.github/actions/source-closure-consumer-profile",
    )
    .map(|_| ())
}

pub(super) fn validate_attempt_artifacts(
    generation: &[&str],
    producer: &[&str],
    joined: &[&str],
) -> Result<(), String> {
    validate_mapping_artifacts(generation, producer, joined)?;
    validate_profile_artifacts(producer, joined)
}

fn validate_mapping_artifacts(
    generation: &[&str],
    producer: &[&str],
    joined: &[&str],
) -> Result<(), String> {
    const MAPPING: &str =
        "name: source-closure-reviewed-mapping-${{ github.run_id }}-${{ github.run_attempt }}";
    for (job, step, name) in [
        (generation, "Upload reviewed source mapping", MAPPING),
        (producer, "Download mapping review inputs", MAPPING),
        (joined, "Download mapping review inputs", MAPPING),
    ] {
        ReleaseGateAudit::exact_trimmed_line(ReleaseGateAudit::step_section(job, step)?, name)?;
    }
    Ok(())
}

fn validate_profile_artifacts(producer: &[&str], joined: &[&str]) -> Result<(), String> {
    for (job, step, name) in [
        (
            producer,
            "Upload validated consumer profile",
            "name: source-closure-consumer-${{ matrix.profile }}-${{ github.run_id }}-${{ github.run_attempt }}",
        ),
        (
            joined,
            "Download macOS consumer profile",
            "name: source-closure-consumer-macos-latest-${{ github.run_id }}-${{ github.run_attempt }}",
        ),
        (
            joined,
            "Download Windows consumer profile",
            "name: source-closure-consumer-windows-latest-${{ github.run_id }}-${{ github.run_attempt }}",
        ),
        (
            joined,
            "Download Linux consumer profile",
            "name: source-closure-consumer-ubuntu-latest-${{ github.run_id }}-${{ github.run_attempt }}",
        ),
    ] {
        ReleaseGateAudit::exact_trimmed_line(ReleaseGateAudit::step_section(job, step)?, name)?;
    }
    Ok(())
}

pub(super) fn validate_join_commands(joined: &[&str]) -> Result<(), String> {
    validate_commands(joined)?;
    validate_join_order(joined)
}

pub(super) fn validate_reviewed_source(
    graph: &SourceClosureWorkflowGraph<'_>,
) -> Result<(), String> {
    validate_reviewed_source_call(graph, SourceClosureWorkflowDocument::Consumer)
}
