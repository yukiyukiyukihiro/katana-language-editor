#[cfg(test)]
use std::collections::BTreeSet;

use super::super::super::fixed_source;
use super::pins;
#[cfg(test)]
use super::{Selected, pins::Outcome};
#[cfg(test)]
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate;
use crate::source_closure::{
    artifact_model::{
        ActionOriginsArtifact, BranchCatalogArtifact, BranchRecord, SourceClosureArtifact,
    },
    fingerprint::sha256_hex,
    requirement_binding::RequirementBindingResult,
};

pub(super) fn verify_core(
    closure: &SourceClosureArtifact,
    sources: &[(&str, &str, &str)],
    read_sdk: impl FnOnce(&str) -> Result<Vec<u8>, String>,
) -> Result<(), String> {
    let path = pins::CORE_DOCUMENT;
    if closure.files.iter().any(|file| file.path == path) {
        fixed_source(sources, path, pins::CORE_DOCUMENT_SHA)?;
        return Ok(());
    }
    if sources.iter().any(|(candidate, _, _)| *candidate == path) {
        return Err("dirty-refresh received an unexpected nonmember core source".into());
    }
    verify_supplement(&read_sdk(path)?)
}

pub(super) fn verify_supplement(bytes: &[u8]) -> Result<(), String> {
    if sha256_hex(bytes) != pins::CORE_DOCUMENT_SHA {
        return Err(format!(
            "reviewed source identity differs: {}",
            pins::CORE_DOCUMENT
        ));
    }
    Ok(())
}

pub(super) fn verify_inputs(
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    RequirementBindingResult::ensure_same_root(&branches.root, &actions.root)?;
    super::verify_update_sources(actions, sources)?;
    for &(path, hash) in pins::EXTRA_SOURCES {
        fixed_source(sources, path, hash)?;
    }
    for (path, hash, _) in pins::ROUTE_FACTS {
        fixed_source(sources, path, hash)?;
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn verify_population(candidates: &[StructuredLeafCandidate]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for candidate in candidates {
        if !ids.insert(&candidate.identity_fingerprint) {
            return Err("dirty-refresh selector received duplicate candidate IDs".into());
        }
        if candidate.requirement_binding.requirement_id == pins::REQUIREMENT
            && !pins::OUTCOMES
                .iter()
                .any(|pin| pin.fingerprint == candidate.identity_fingerprint)
        {
            return Err("unreviewed dirty-refresh source candidate".into());
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn select_outcome<'a>(
    outcome: &'static Outcome,
    candidates: &'a [StructuredLeafCandidate],
    branches: &BranchCatalogArtifact,
) -> Result<Selected<'a>, String> {
    let candidate = candidates
        .iter()
        .find(|candidate| candidate.identity_fingerprint == outcome.fingerprint)
        .ok_or("reviewed dirty-refresh candidate is missing")?;
    verify_candidate(outcome, candidate)?;
    let matches = branches
        .branches
        .iter()
        .filter(|branch| branch.branch_id == outcome.branch_id)
        .collect::<Vec<_>>();
    let [branch] = matches.as_slice() else {
        return Err("dirty-refresh handler branch is missing or duplicated".into());
    };
    verify_branch(outcome, branch)?;
    Ok(Selected { candidate, outcome })
}

#[cfg(test)]
fn verify_candidate(outcome: &Outcome, candidate: &StructuredLeafCandidate) -> Result<(), String> {
    let binding = &candidate.requirement_binding;
    if binding.requirement_id != pins::REQUIREMENT
        || binding.short_reference != pins::DOCUMENT
        || binding.source_path != pins::DOCUMENT
        || binding.source_sha256 != pins::DOCUMENT_SHA
        || binding.branch_id != outcome.branch_id
        || (binding.span_start_line, binding.span_end_line) != outcome.lines
        || binding.source_excerpt_sha256 != outcome.excerpt
    {
        return Err("dirty-refresh candidate requirement or handler identity differs".into());
    }
    /* WHY: 同一 emitter の14 bindingを含む経路全体を固定し、patternや起点の交換も拒否する。 */
    let bytes = serde_json::to_vec(&candidate.route).map_err(|error| error.to_string())?;
    if sha256_hex(&bytes) != pins::ROUTE_SHA {
        return Err("dirty-refresh complete action route differs".into());
    }
    Ok(())
}

#[cfg(test)]
fn verify_branch(outcome: &Outcome, branch: &BranchRecord) -> Result<(), String> {
    if !matches_branch(
        branch,
        pins::DOCUMENT,
        "impl::handle_update_buffer",
        ("if_then", outcome.lines, outcome.excerpt),
    ) {
        return Err("dirty-refresh handler branch source differs".into());
    }
    Ok(())
}

pub(super) fn matches_branch(
    branch: &BranchRecord,
    path: &str,
    symbol: &str,
    (kind, lines, excerpt): (&str, (usize, usize), &str),
) -> bool {
    branch.file == path
        && branch.symbol == symbol
        && branch.kind == kind
        && (branch.span.start_line, branch.span.end_line) == lines
        && branch.source_excerpt_sha256 == excerpt
        && sha256_hex(branch.condition.as_bytes()) == excerpt
}
