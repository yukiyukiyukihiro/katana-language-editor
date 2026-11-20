use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_graph::{
    SourceClosureWorkflowDocument, SourceClosureWorkflowGraph,
};

mod anchor_handoff;

pub(crate) const SOURCE_COLLECTION_DIRECTORY: &str =
    "target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/source-collection";

pub(crate) const CANONICAL_ARTIFACT_DIRECTORY: &str =
    "artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts";

impl ReleaseGateAudit {
    pub(crate) fn validate_source_closure_artifact_handoff_contract(
        graph: &SourceClosureWorkflowGraph<'_>,
    ) -> Result<(), String> {
        validate_source_closure_subcontracts(graph)?;
        let native = graph.job(SourceClosureWorkflowDocument::Consumer, "native-host-e2e")?;
        let step = Self::step_section(&native, "Run full KatanA editor parity gate")?;
        let command = step
            .iter()
            .map(|line| line.trim())
            .collect::<Vec<_>>()
            .join(" ");
        let expected =
            format!("KATANA_PARITY_SOURCE_CLOSURE_ARTIFACT_DIR={CANONICAL_ARTIFACT_DIRECTORY}");
        if !command.contains(&expected) {
            return Err(format!(
                "source-closure native parity gate is missing canonical artifact directory `{CANONICAL_ARTIFACT_DIRECTORY}`"
            ));
        }
        Ok(())
    }

    fn validate_source_closure_kle_checkout_commit_contract(
        graph: &SourceClosureWorkflowGraph<'_>,
    ) -> Result<(), String> {
        for (document, job_name) in source_closure_kle_jobs() {
            let job = graph.job(document, job_name)?;
            let checkout = Self::step_section(&job, "Checkout KLE")?;
            Self::exact_trimmed_line(checkout, "ref: ${{ github.sha }}").map_err(|_| {
                "source-closure KLE checkouts must pin the immutable triggering commit with github.sha".to_string()
            })?;
        }
        Ok(())
    }

    fn validate_source_closure_kle_release_parity(
        graph: &SourceClosureWorkflowGraph<'_>,
    ) -> Result<(), String> {
        let joined = graph.job(
            SourceClosureWorkflowDocument::Consumer,
            "validate-joined-consumer",
        )?;
        let step = Self::step_section(&joined, "Validate KLE release parity")?;
        let artifact =
            format!("KATANA_PARITY_SOURCE_CLOSURE_ARTIFACT_DIR: {CANONICAL_ARTIFACT_DIRECTORY}");
        if !step.iter().any(|line| line.trim() == artifact)
            || !step.iter().any(|line| {
                line.trim()
                    == "run: cargo run --locked -p katana-parity-check -- --mode kle-release"
            })
        {
            return Err("source-closure join job must validate KLE release parity using the canonical artifact directory".into());
        }
        Ok(())
    }

    fn validate_source_closure_canonical_git_checkout(
        graph: &SourceClosureWorkflowGraph<'_>,
    ) -> Result<(), String> {
        let capture = graph.job(SourceClosureWorkflowDocument::Generation, "capture-profile")?;
        let step = Self::step_section(&capture, "Disable Git line-ending conversion")?;
        let expected = "run: git config --global core.autocrlf false";
        if !step.iter().any(|line| line.trim() == expected) {
            return Err(format!(
                "source-closure capture-profile must run `{expected}` before checkout"
            ));
        }
        Ok(())
    }

    fn validate_source_closure_fixed_dependency_fetch(
        graph: &SourceClosureWorkflowGraph<'_>,
    ) -> Result<(), String> {
        let capture = graph.job(SourceClosureWorkflowDocument::Generation, "capture-profile")?;
        let step = Self::step_section(&capture, "Fetch fixed KatanA dependencies")?;
        let expected = "run: cargo fetch --locked --manifest-path ../katana/Cargo.toml";
        if !step.iter().any(|line| line.trim() == expected) {
            return Err(format!(
                "source-closure capture-profile must run `{expected}` before offline metadata capture"
            ));
        }
        Ok(())
    }
}

fn validate_source_closure_subcontracts(
    graph: &SourceClosureWorkflowGraph<'_>,
) -> Result<(), String> {
    ReleaseGateAudit::validate_source_closure_kuc_checkout_contract(graph)?;
    ReleaseGateAudit::validate_source_closure_kle_checkout_commit_contract(graph)?;
    ReleaseGateAudit::validate_source_closure_canonical_git_checkout(graph)?;
    ReleaseGateAudit::validate_source_closure_fixed_dependency_fetch(graph)?;
    ReleaseGateAudit::validate_source_closure_kle_release_parity(graph)?;
    ReleaseGateAudit::validate_consumer_job_dependencies(graph)?;
    ReleaseGateAudit::validate_source_anchor_catalog_handoff(graph)
}

const SOURCE_CLOSURE_KLE_JOB_COUNT: usize = 6;

fn source_closure_kle_jobs()
-> [(SourceClosureWorkflowDocument, &'static str); SOURCE_CLOSURE_KLE_JOB_COUNT] {
    [
        (SourceClosureWorkflowDocument::Generation, "capture-profile"),
        (
            SourceClosureWorkflowDocument::Generation,
            "assemble-validate-materialize",
        ),
        (
            SourceClosureWorkflowDocument::Consumer,
            "produce-consumer-profile",
        ),
        (
            SourceClosureWorkflowDocument::Consumer,
            "validate-joined-consumer",
        ),
        (SourceClosureWorkflowDocument::Consumer, "native-host-e2e"),
        (SourceClosureWorkflowDocument::HostEffect, "host-effect"),
    ]
}
