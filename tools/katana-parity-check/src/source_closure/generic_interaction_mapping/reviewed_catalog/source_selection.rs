use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::super::reviewed_tab_popup::{REVIEWED_POPUP_ROUTE_COUNT, reviewed_candidates};
use crate::source_closure::{
    artifact_model::{ActionOriginsArtifact, BranchCatalogArtifact, SourceClosureArtifact},
    fingerprint::sha256_hex,
    requirement_binding::RequirementBindingResult,
    source_action_binding::SourceActionBindingReport,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

mod origin;

#[derive(Serialize)]
pub(in crate::source_closure) struct SourceSelection {
    schema: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    source_candidates_fingerprint: String,
    matched_by_tab_selector: Vec<String>,
    not_evaluated: Vec<String>,
}

pub(in crate::source_closure) fn inspect(
    report: &StructuredLeafCandidatesReport,
    source: &SourceClosureArtifact,
    branches: &BranchCatalogArtifact,
    requirements: &RequirementBindingResult,
    routes: &SourceActionBindingReport,
    origins: &ActionOriginsArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<SourceSelection, String> {
    let all = unique_ids(
        report
            .candidates
            .iter()
            .map(|candidate| candidate.identity_fingerprint.as_str()),
    )?;
    verify_report(report, source, branches, requirements, routes)?;
    verify_sources(source, sources)?;
    origin::verify(report, origins)?;
    let matched = unique_ids(
        reviewed_candidates(report, sources)?
            .into_iter()
            .map(|candidate| candidate.identity_fingerprint.as_str()),
    )?;
    partition(report, &all, &matched)
}

fn verify_report(
    report: &StructuredLeafCandidatesReport,
    source: &SourceClosureArtifact,
    branches: &BranchCatalogArtifact,
    requirements: &RequirementBindingResult,
    routes: &SourceActionBindingReport,
) -> Result<(), String> {
    let expected = StructuredLeafCandidatesReport::build(source, branches, requirements, routes)?;
    let encode = |value| serde_json::to_vec(value).map_err(|error| error.to_string());
    if encode(report)? != encode(&expected)? {
        return Err("source selection candidate report differs from checked bindings".into());
    }
    Ok(())
}

fn verify_sources(
    source: &SourceClosureArtifact,
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    let closure = source
        .files
        .iter()
        .map(|file| (file.path.as_str(), file.sha256.as_str()))
        .collect::<BTreeMap<_, _>>();
    let mut seen = BTreeSet::new();
    for &(path, sha, text) in sources {
        if !seen.insert(path) {
            return Err(format!("duplicate captured source: {path}"));
        }
        if closure.get(path) != Some(&sha) || sha256_hex(text.as_bytes()) != sha {
            return Err(format!("captured source SHA mismatch: {path}"));
        }
    }
    if seen.len() != closure.len() {
        return Err("captured source population differs from closure".into());
    }
    Ok(())
}

fn unique_ids<'a>(ids: impl IntoIterator<Item = &'a str>) -> Result<BTreeSet<&'a str>, String> {
    let mut unique = BTreeSet::new();
    for id in ids {
        if !unique.insert(id) {
            return Err(format!("duplicate source candidate fingerprint: {id}"));
        }
    }
    Ok(unique)
}

fn partition(
    report: &StructuredLeafCandidatesReport,
    all: &BTreeSet<&str>,
    matched: &BTreeSet<&str>,
) -> Result<SourceSelection, String> {
    if !matched.is_subset(all) || matched.len() != REVIEWED_POPUP_ROUTE_COUNT {
        return Err("tab selector population differs from the reviewed routes".into());
    }
    Ok(SourceSelection {
        schema: "kle.reviewed-source-selection-diagnostic.v1",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        source_candidates_fingerprint: report.fingerprint.clone(),
        matched_by_tab_selector: matched.iter().map(|&id| id.to_owned()).collect(),
        not_evaluated: all.difference(matched).map(|&id| id.to_owned()).collect(),
    })
}
