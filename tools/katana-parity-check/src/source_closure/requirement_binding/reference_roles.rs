use super::{RequirementBindingResult, RequirementBindingUnresolved};
use crate::source_closure::{
    branch_catalog::ValidatedScopeSourceBytes,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

mod evidence;
mod model;
pub(in crate::source_closure) mod pins;
mod rows;
#[cfg(test)]
pub(in crate::source_closure) use evidence::source_paths;
pub(in crate::source_closure) use model::ReviewedReferenceBindings;
pub(in crate::source_closure) use model::{
    PinnedRoleEvidence, ReferenceDisposition, ReferenceKey, ReferenceRole, ReviewedReferenceBinding,
};

impl ReviewedReferenceBindings {
    pub(in crate::source_closure) fn derive(
        t2: &RequirementBindingResult,
        structured: &StructuredLeafCandidatesReport,
        sources: &[ValidatedScopeSourceBytes<'_>],
    ) -> Result<Self, String> {
        if structured.requirement_binding_fingerprint != t2.fingerprint {
            return Err("reviewed references have a foreign structured parent".into());
        }
        Ok(Self {
            requirement_binding_fingerprint: t2.fingerprint.clone(),
            structured_candidates_fingerprint: structured.fingerprint.clone(),
            entries: rows::derive(t2, structured, sources)?,
        })
    }
}

pub(in crate::source_closure) fn match_reviewed_key<'a>(
    unresolved: &'a [RequirementBindingUnresolved],
    spec: &pins::EntrySpec,
) -> Result<Option<&'a RequirementBindingUnresolved>, String> {
    let mut matches = unresolved.iter().filter(|row| {
        row.requirement_id == spec.requirement_id && row.source_path == spec.unresolved_source_path
    });
    let Some(row) = matches.next() else {
        return Ok(None);
    };
    if matches.next().is_some()
        || row.short_reference != spec.short_reference
        || row.reason != spec.reason
    {
        return Err(format!(
            "duplicate or changed T2 reference: {} at {}",
            spec.requirement_id, spec.unresolved_source_path
        ));
    }
    Ok(Some(row))
}
