use std::collections::BTreeSet;

use super::{Selected, parent_route, pins, source};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, BranchRecord},
    requirement_binding::{RequirementBinding, RequirementBindingResult},
    source_action_binding::SourceActionBindingReport,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

pub(super) fn select<'a>(
    t2: &RequirementBindingResult,
    t3: &SourceActionBindingReport,
    structured: &'a StructuredLeafCandidatesReport,
    branches: &BranchCatalogArtifact,
) -> Result<Vec<Selected<'a>>, String> {
    verify_parent_links(t2, t3, structured, branches)?;
    let (handlers, bindings) = reviewed_bindings(t2, branches)?;
    let route = parent_route::reviewed_route(t3, &bindings)?;
    let candidates = parent_route::reviewed_candidates(structured, &route, &bindings)?;
    pins::OUTCOMES
        .iter()
        .zip(handlers)
        .map(|(outcome, binding)| {
            let candidate = candidates
                .iter()
                .copied()
                .find(|candidate| &candidate.requirement_binding == binding)
                .ok_or("reviewed dirty-refresh candidate is missing")?;
            Ok(Selected { candidate, outcome })
        })
        .collect()
}

fn verify_parent_links(
    t2: &RequirementBindingResult,
    t3: &SourceActionBindingReport,
    structured: &StructuredLeafCandidatesReport,
    branches: &BranchCatalogArtifact,
) -> Result<(), String> {
    for root in [&t2.root, &t3.root, &structured.root] {
        RequirementBindingResult::ensure_same_root(&branches.root, root)?;
    }
    if t3.requirement_binding_fingerprint != t2.fingerprint
        || structured.requirement_binding_fingerprint != t2.fingerprint
        || structured.source_action_binding_fingerprint != t3.fingerprint
    {
        return Err("dirty-refresh parent binding fingerprints differ".into());
    }
    Ok(())
}

type OrderedBindings<'a> = ([&'a RequirementBinding; 2], Vec<&'a RequirementBinding>);

fn reviewed_bindings<'a>(
    t2: &'a RequirementBindingResult,
    branches: &BranchCatalogArtifact,
) -> Result<OrderedBindings<'a>, String> {
    let ids = branches
        .branches
        .iter()
        .map(|b| &b.branch_id)
        .collect::<BTreeSet<_>>();
    if ids.len() != branches.branches.len() {
        return Err("dirty-refresh parent has duplicate branch IDs".into());
    }
    let [preview, search] = pins::OUTCOMES;
    let handlers = [
        handler_binding(t2, branches, preview)?,
        handler_binding(t2, branches, search)?,
    ];
    let mut members = BTreeSet::new();
    for binding in handlers.into_iter().chain(editor_bindings(t2, branches)?) {
        if !members.insert(SourceActionBindingReport::binding_id(binding)) {
            return Err("dirty-refresh parent binding is duplicated".into());
        }
    }
    let ordered = t2
        .bindings
        .iter()
        .filter(|binding| members.contains(&SourceActionBindingReport::binding_id(binding)))
        .collect::<Vec<_>>();
    if ordered.len() != members.len() {
        return Err("dirty-refresh parent binding IDs are not unique".into());
    }
    Ok((handlers, ordered))
}

fn handler_binding<'a>(
    t2: &'a RequirementBindingResult,
    branches: &BranchCatalogArtifact,
    pin: &pins::Outcome,
) -> Result<&'a RequirementBinding, String> {
    let branch = unique_branch(
        branches,
        pins::DOCUMENT,
        "impl::handle_update_buffer",
        ("if_then", pin.lines, pin.excerpt),
    )?;
    unique_binding(
        t2,
        branch,
        pins::REQUIREMENT,
        pins::DOCUMENT,
        pins::DOCUMENT_SHA,
    )
}

fn editor_bindings<'a>(
    t2: &'a RequirementBindingResult,
    branches: &BranchCatalogArtifact,
) -> Result<Vec<&'a RequirementBinding>, String> {
    let mut result = Vec::new();
    for &pin in pins::EDITOR_BRANCHES {
        let branch = unique_branch(branches, pins::EDITOR, "impl::render", pin)?;
        for &(requirement, reference) in pins::EDITOR_REQUIREMENTS {
            result.push(unique_binding(
                t2,
                branch,
                requirement,
                reference,
                pins::EDITOR_SHA,
            )?);
        }
    }
    Ok(result)
}

fn unique_branch<'a>(
    branches: &'a BranchCatalogArtifact,
    path: &str,
    symbol: &str,
    pin: (&str, (usize, usize), &str),
) -> Result<&'a BranchRecord, String> {
    let mut found = branches
        .branches
        .iter()
        .filter(|branch| source::matches_branch(branch, path, symbol, pin));
    let branch = found
        .next()
        .ok_or("reviewed dirty-refresh parent branch is missing")?;
    if found.next().is_some() {
        return Err("reviewed dirty-refresh parent branch is not unique".into());
    }
    Ok(branch)
}

fn unique_binding<'a>(
    t2: &'a RequirementBindingResult,
    branch: &BranchRecord,
    requirement: &str,
    reference: &str,
    sha: &str,
) -> Result<&'a RequirementBinding, String> {
    let mut found = t2.bindings.iter().filter(|binding| {
        binding.requirement_id == requirement && binding.branch_id == branch.branch_id
    });
    let binding = found
        .next()
        .ok_or("reviewed dirty-refresh parent T2 binding is missing")?;
    if found.next().is_some()
        || binding.short_reference != reference
        || binding.source_path != branch.file
        || binding.source_sha256 != sha
        || binding.span_start_line != branch.span.start_line
        || binding.span_end_line != branch.span.end_line
        || binding.source_excerpt_sha256 != branch.source_excerpt_sha256
    {
        return Err("reviewed dirty-refresh parent T2 binding differs or is not unique".into());
    }
    Ok(binding)
}
