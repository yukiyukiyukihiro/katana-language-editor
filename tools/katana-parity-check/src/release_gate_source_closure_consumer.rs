use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_graph::{
    SourceClosureWorkflowDocument, SourceClosureWorkflowGraph,
};

#[path = "release_gate_source_closure_consumer_validation.rs"]
mod validation;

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
        validation::validate_generator_contract(&generation)?;
        validation::validate_reviewed_source(graph)?;
        validation::validate_dependencies(&producer, &joined)?;
        validation::validate_attempt_artifacts(&generation, &producer, &joined)?;
        validation::validate_join_commands(&joined)
    }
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
