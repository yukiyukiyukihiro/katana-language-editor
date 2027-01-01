use super::{
    ReferenceDisposition, ReferenceKey, ReviewedReferenceBinding,
    evidence::role_evidence,
    match_reviewed_key,
    pins::{ENTRIES, EntrySpec},
};
use crate::source_closure::{
    branch_catalog::ValidatedScopeSourceBytes, requirement_binding::RequirementBindingResult,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};
use std::collections::BTreeMap;

pub(super) fn derive(
    t2: &RequirementBindingResult,
    structured: &StructuredLeafCandidatesReport,
    sources: &[ValidatedScopeSourceBytes<'_>],
) -> Result<Vec<ReviewedReferenceBinding>, String> {
    let mut rows = BTreeMap::new();
    for spec in ENTRIES {
        let key = reference_key(spec);
        let row = rows.entry(key.clone()).or_insert(ReviewedReferenceBinding {
            key,
            disposition: disposition(t2, spec)?,
            edges: Vec::new(),
        });
        row.edges.push(role_evidence(spec, structured, sources)?);
    }
    let mut entries = rows.into_values().collect::<Vec<_>>();
    for row in &mut entries {
        row.edges.sort_by(|a, b| {
            (&a.evidence_path, a.line_range).cmp(&(&b.evidence_path, b.line_range))
        });
    }
    Ok(entries)
}

fn reference_key(spec: &EntrySpec) -> ReferenceKey {
    ReferenceKey {
        requirement_id: spec.requirement_id.into(),
        short_reference: spec.short_reference.into(),
        source_path: spec.unresolved_source_path.into(),
    }
}

fn disposition(
    t2: &RequirementBindingResult,
    spec: &EntrySpec,
) -> Result<ReferenceDisposition, String> {
    let unresolved = match_reviewed_key(&t2.unresolved, spec)?;
    let bound = bound_branches(t2, spec)?;
    match (unresolved, bound.is_empty()) {
        (Some(row), true) => Ok(ReferenceDisposition::Unresolved {
            reason: row.reason.clone(),
        }),
        (None, false) => Ok(ReferenceDisposition::Bound { branch_ids: bound }),
        _ => Err(format!(
            "missing or ambiguous T2 reference: {} at {}",
            spec.requirement_id, spec.unresolved_source_path
        )),
    }
}

fn bound_branches(t2: &RequirementBindingResult, spec: &EntrySpec) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    for binding in t2.bindings.iter().filter(|row| {
        row.requirement_id == spec.requirement_id && row.source_path == spec.unresolved_source_path
    }) {
        if binding.short_reference != spec.short_reference
            || binding.branch_id.is_empty()
            || ids.contains(&binding.branch_id)
        {
            return Err("bound reference has foreign metadata or duplicate branch".into());
        }
        ids.push(binding.branch_id.clone());
    }
    ids.sort();
    Ok(ids)
}
