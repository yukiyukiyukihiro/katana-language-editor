use super::super::super::artifact_model::SourceClosureArtifact;
use super::super::super::fingerprint::sha256_hex;
use super::super::super::requirement_binding::RequirementBindingResult;
use super::super::super::scan_state::ScanState;
use super::super::facts::source_file_index;
use super::super::order::{candidate_order, ensure_same_root, unresolved_order};
use super::super::types::{
    BRANCH_SPAN_PRECISION, FingerprintInput, SourceActionBindingReport, SourceActionUnresolved,
};

#[path = "build_support_facts.rs"]
mod facts;
#[path = "build_support_routes.rs"]
mod routes;
#[path = "build_support_unresolved.rs"]
mod unresolved;

pub(super) fn build(
    state: &ScanState,
    source: &SourceClosureArtifact,
    requirements: &RequirementBindingResult,
) -> Result<SourceActionBindingReport, String> {
    ensure_same_root(&source.root, &requirements.root)?;
    let source_files = source_file_index(source)?;
    super::super::facts::verify_requirement_bindings(requirements, &source_files)?;
    let mut indexed = facts::Index::build(state, &source_files);
    let (candidates, route_unresolved, matched) = routes::join(&indexed, requirements);
    let mut unresolved = std::mem::take(&mut indexed.unresolved);
    unresolved.extend(route_unresolved);
    let unmatched = unresolved::append(
        state,
        &source_files,
        &indexed,
        requirements,
        &matched,
        &mut unresolved,
    )?;
    finish(source, requirements, candidates, unresolved, unmatched)
}

fn finish(
    source: &SourceClosureArtifact,
    requirements: &RequirementBindingResult,
    mut candidates: Vec<super::super::types::SourceActionRouteCandidate>,
    mut unresolved: Vec<SourceActionUnresolved>,
    unmatched: Vec<String>,
) -> Result<SourceActionBindingReport, String> {
    candidates.sort_by(candidate_order);
    unresolved.sort_by(unresolved_order);
    let digest = FingerprintInput {
        root: &source.root,
        requirement_binding_fingerprint: &requirements.fingerprint,
        branch_span_precision: BRANCH_SPAN_PRECISION,
        candidates: &candidates,
        unresolved: &unresolved,
        unmatched_requirement_binding_ids: &unmatched,
    };
    let bytes = serde_json::to_vec(&digest)
        .map_err(|error| format!("serialize source action binding fingerprint: {error}"))?;
    Ok(SourceActionBindingReport {
        root: source.root.clone(),
        requirement_binding_fingerprint: requirements.fingerprint.clone(),
        branch_span_precision: BRANCH_SPAN_PRECISION.into(),
        candidates,
        unresolved,
        unmatched_requirement_binding_ids: unmatched,
        fingerprint: sha256_hex(&bytes),
    })
}
