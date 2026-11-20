use super::super::{
    GenericInteractionMapping, reviewed_text_edit::verify_update_sources, validation,
};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    artifact_model::{ActionOriginsArtifact, BranchCatalogArtifact},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    requirement_binding::RequirementBindingResult,
    structured_leaf_candidates::StructuredLeafCandidate,
};

mod parent;
mod parent_route;
mod pins;
mod projection;
mod source;

pub(in crate::source_closure) struct Selected<'a> {
    candidate: &'a StructuredLeafCandidate,
    outcome: &'static pins::Outcome,
}

#[cfg(test)]
fn select<'a>(
    candidates: &'a [StructuredLeafCandidate],
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    sources: &[(&str, &str, &str)],
    core: &[u8],
) -> Result<Vec<Selected<'a>>, String> {
    source::verify_inputs(branches, actions, sources)?;
    source::verify_supplement(core)?;
    source::verify_population(candidates)?;
    pins::OUTCOMES
        .iter()
        .map(|outcome| source::select_outcome(outcome, candidates, branches))
        .collect()
}

pub(super) fn inspect(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    sources: &[(&str, &str, &str)],
    closure: &SourceClosureArtifact,
    read_sdk: impl FnOnce(&str) -> Result<Vec<u8>, String>,
) -> Result<GenericInteractionMapping, String> {
    if !evidence.branch_scopes.is_captured() {
        return Err("dirty-refresh requires Captured parent evidence".into());
    }
    RequirementBindingResult::ensure_same_root(&closure.root, &branches.root)?;
    source::verify_inputs(branches, actions, sources)?;
    source::verify_core(closure, sources, read_sdk)?;
    let selected = parent::select(&evidence.t2, &evidence.t3, &evidence.structured, branches)?;
    project(evidence, branches, &selected)
}

fn project(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    selected: &[Selected<'_>],
) -> Result<GenericInteractionMapping, String> {
    let leafs = evidence.project_leafs(branches)?;
    let mappings = selected
        .iter()
        .map(|selection| projection::mapping(selection, &leafs))
        .collect::<Result<Vec<_>, _>>()?;
    let fragment = GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings,
    };
    if validation::index_entries(&fragment)?.len() != pins::OUTCOMES.len() {
        return Err("dirty-refresh projection does not contain exactly two rows".into());
    }
    Ok(fragment)
}

#[cfg(test)]
mod tests;
