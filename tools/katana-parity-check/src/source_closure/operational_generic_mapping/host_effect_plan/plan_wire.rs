use serde::Serialize;

use super::super::super::requirement_binding::RequirementBinding;
use super::super::super::requirement_diagnostic::collapse_relation::CollapseRelationDiagnostic;
use super::super::super::source_action_binding::SourceActionRouteCandidate;

#[derive(Debug, Serialize)]
pub(super) struct HostEffectPlan {
    pub(super) schema: &'static str,
    pub(super) planned_run_id: String,
    pub(super) profile_id: String,
    pub(super) source_closure_sha256: String,
    pub(super) profile_fingerprint: String,
    pub(super) mapping_sha256: String,
    #[serde(flatten)]
    pub(super) stages: HostEffectStages,
}

#[derive(Debug, Default, Serialize)]
pub(super) struct HostEffectStages {
    pub(super) in_process_host: Vec<HostEffectStage>,
    pub(super) native_external_host: Vec<HostEffectStage>,
}

#[derive(Debug, Serialize)]
pub(super) struct HostEffectStage {
    pub(super) leaf_id: String,
    pub(super) source_candidate_fingerprint: String,
    pub(super) effect_kind: String,
    pub(super) source_branch_ids: Vec<String>,
    pub(super) action_origin_ids: Vec<String>,
    pub(super) source_action_route: SourceActionRouteCandidate,
    pub(super) requirement_binding: RequirementBindingAnchor,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) collapse_relation: Option<CollapseRelationDiagnostic>,
}

#[derive(Debug, Serialize)]
pub(super) struct RequirementBindingAnchor {
    pub(super) source_path: String,
    pub(super) source_sha256: String,
    pub(super) span_start_line: usize,
    pub(super) span_end_line: usize,
    pub(super) source_excerpt_sha256: String,
}

impl From<&RequirementBinding> for RequirementBindingAnchor {
    fn from(binding: &RequirementBinding) -> Self {
        Self {
            source_path: binding.source_path.clone(),
            source_sha256: binding.source_sha256.clone(),
            span_start_line: binding.span_start_line,
            span_end_line: binding.span_end_line,
            source_excerpt_sha256: binding.source_excerpt_sha256.clone(),
        }
    }
}
