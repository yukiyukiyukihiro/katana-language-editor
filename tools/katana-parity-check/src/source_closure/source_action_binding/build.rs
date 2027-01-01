use super::super::artifact_model::SourceClosureArtifact;
use super::super::requirement_binding::RequirementBindingResult;
use super::super::scan_state::ScanState;
use super::types::SourceActionBindingReport;

#[path = "build_support.rs"]
mod support;

impl SourceActionBindingReport {
    pub(crate) fn build(
        state: &ScanState,
        source: &SourceClosureArtifact,
        requirements: &RequirementBindingResult,
    ) -> Result<Self, String> {
        support::build(state, source, requirements)
    }
}
