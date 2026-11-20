use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_consumer_join::{validate_commands, validate_join_order};
use crate::release_gate_source_closure_generation::{
    reject_generator_consumer_admission, validate_generation_outputs, validate_reviewed_source_call,
};
use crate::release_gate_source_closure_graph::{
    SourceClosureWorkflowDocument, SourceClosureWorkflowGraph,
};

impl ReleaseGateAudit {
    pub(super) fn validate_consumer_job_dependencies(
        graph: &SourceClosureWorkflowGraph<'_>,
    ) -> Result<(), String> {
        let generation = graph.lines(SourceClosureWorkflowDocument::Generation);
        let producer = graph.job(
            SourceClosureWorkflowDocument::Consumer,
            "produce-consumer-profile",
        )?;
        let joined = graph.job(
            SourceClosureWorkflowDocument::Consumer,
            "validate-joined-consumer",
        )?;
        validate_generator_contract(&generation)?;
        validate_reviewed_source_call(graph, SourceClosureWorkflowDocument::Consumer)?;
        validate_dependencies(&producer, &joined)?;
        validate_attempt_artifacts(&generation, &producer, &joined)?;
        validate_commands(&joined)?;
        validate_join_order(&joined)
    }
}

fn validate_generator_contract(generation: &[&str]) -> Result<(), String> {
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

fn validate_dependencies(producer: &[&str], joined: &[&str]) -> Result<(), String> {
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
    )?;
    Ok(())
}

fn validate_attempt_artifacts(
    generation: &[&str],
    producer: &[&str],
    joined: &[&str],
) -> Result<(), String> {
    let mapping =
        "name: source-closure-reviewed-mapping-${{ github.run_id }}-${{ github.run_attempt }}";
    validate_mapping_artifacts(generation, producer, joined, mapping)?;
    validate_consumer_profile_artifacts(producer, joined)
}

fn validate_mapping_artifacts(
    generation: &[&str],
    producer: &[&str],
    joined: &[&str],
    mapping: &str,
) -> Result<(), String> {
    for (job, step, name) in [
        (generation, "Upload reviewed source mapping", mapping),
        (producer, "Download mapping review inputs", mapping),
        (joined, "Download mapping review inputs", mapping),
    ] {
        let step = ReleaseGateAudit::step_section(job, step)?;
        ReleaseGateAudit::exact_trimmed_line(step, name)?;
    }
    Ok(())
}

fn validate_consumer_profile_artifacts(producer: &[&str], joined: &[&str]) -> Result<(), String> {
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
        let step = ReleaseGateAudit::step_section(job, step)?;
        ReleaseGateAudit::exact_trimmed_line(step, name)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::ReleaseGateAudit;
    use crate::release_gate_source_closure_test_graph::{
        WorkflowFixtureDocument, WorkflowGraphFixture,
    };

    #[test]
    fn release_gate_rejects_raw_profile_download_without_attempt() -> Result<(), String> {
        let mut fixture = fixture()?;
        assert!(!fixture.document(WorkflowFixtureDocument::Consumer).contains(
            "name: source-closure-profile-windows-latest-${{ github.run_id }}-${{ github.run_attempt }}"
        ));
        fixture.replace_expected(
            WorkflowFixtureDocument::Generation,
            "name: source-closure-profile-windows-latest-${{ github.run_id }}-${{ github.run_attempt }}",
            "name: source-closure-profile-windows-latest-${{ github.run_id }}",
            1,
        )?;
        assert!(matches!(
            ReleaseGateAudit::validate_consumer_job_dependencies(&fixture.graph()),
            Err(message) if message.contains("source-closure-profile-windows-latest")
        ));
        Ok(())
    }

    #[test]
    fn release_gate_rejects_consumer_join_without_output_parent() -> Result<(), String> {
        let mut fixture = fixture()?;
        fixture.replace_expected(
            WorkflowFixtureDocument::Consumer,
            "run: mkdir -p artifacts/v0-1-0/source-closure-input/",
            "run: test -d artifacts/v0-1-0/source-closure-input/",
            1,
        )?;
        assert!(matches!(
            ReleaseGateAudit::validate_consumer_job_dependencies(&fixture.graph()),
            Err(message) if message.contains("mkdir -p artifacts/v0-1-0/source-closure-input")
        ));
        Ok(())
    }

    #[test]
    fn release_gate_rejects_late_consumer_join_directory_preparation() {
        let valid = [
            "      - name: Prepare consumer join destination",
            "      - name: Join verified consumer profiles",
            "      - name: Validate KLE release parity",
            "      - name: Upload assembled source-closure evidence",
        ];
        assert!(
            crate::release_gate_source_closure_consumer_join::validate_join_order(&valid).is_ok()
        );
        let joined = [
            "      - name: Join verified consumer profiles",
            "      - name: Prepare consumer join destination",
            "      - name: Validate KLE release parity",
            "      - name: Upload assembled source-closure evidence",
        ];
        assert!(
            crate::release_gate_source_closure_consumer_join::validate_join_order(&joined).is_err()
        );
    }

    #[test]
    fn release_gate_rejects_consumer_join_without_profile_dependency() -> Result<(), String> {
        let mut fixture = fixture()?;
        fixture.replace_expected(
            WorkflowFixtureDocument::Consumer,
            "needs: [reviewed-source, produce-consumer-profile]",
            "needs: reviewed-source",
            1,
        )?;
        assert!(ReleaseGateAudit::validate_consumer_job_dependencies(&fixture.graph()).is_err());
        Ok(())
    }

    #[test]
    fn release_gate_rejects_consumer_producer_with_disabled_failure() -> Result<(), String> {
        let mut fixture = fixture()?;
        fixture.replace_expected(
            WorkflowFixtureDocument::Consumer,
            "      - name: Produce validated consumer profile",
            "      - name: Produce validated consumer profile\n        continue-on-error: true",
            1,
        )?;
        assert!(matches!(
            ReleaseGateAudit::validate_consumer_job_dependencies(&fixture.graph()),
            Err(message) if message.contains("consumer producer must fail closed")
        ));
        Ok(())
    }

    #[test]
    fn release_gate_rejects_consumer_without_reviewed_source_dependency() -> Result<(), String> {
        let mut fixture = fixture()?;
        fixture.replace_expected(
            WorkflowFixtureDocument::Consumer,
            "needs: reviewed-source",
            "needs: source-closure-generation",
            1,
        )?;
        assert!(ReleaseGateAudit::validate_consumer_job_dependencies(&fixture.graph()).is_err());
        Ok(())
    }

    #[test]
    fn release_gate_rejects_consumer_without_reusable_generation_call() -> Result<(), String> {
        let mut fixture = fixture()?;
        fixture.replace_expected(
            WorkflowFixtureDocument::Consumer,
            "uses: ./.github/workflows/source-closure-generation.yml",
            "uses: ./.github/workflows/other.yml",
            1,
        )?;
        assert!(ReleaseGateAudit::validate_consumer_job_dependencies(&fixture.graph()).is_err());
        Ok(())
    }

    #[test]
    fn release_gate_rejects_generator_consumer_plan_admission() -> Result<(), String> {
        let mut fixture = fixture()?;
        fixture.replace_expected(
            WorkflowFixtureDocument::Generation,
            "run: python3 scripts/testing/kle_host_workflow_mapping.py",
            "run: cargo run --locked -p katana-parity-check -- source-closure emit-consumer-plan",
            1,
        )?;
        assert!(matches!(
            ReleaseGateAudit::validate_consumer_job_dependencies(&fixture.graph()),
            Err(message) if message.contains("must not require consumer-plan admission")
        ));
        Ok(())
    }

    fn fixture() -> Result<WorkflowGraphFixture, String> {
        let fixture = WorkflowGraphFixture::active();
        fixture.assert_valid()?;
        Ok(fixture)
    }
}
