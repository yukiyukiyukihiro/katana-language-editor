#![cfg(test)]

use super::{assertions, fixture::Case};
use crate::source_closure::{
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    source_reference_closure::{ReferenceClosureCapture, family, model::SourceDisposition},
};

mod calls;
mod metadata;
mod omissions;
pub(super) fn calls(case: &Case<'_>) -> Result<(), String> {
    calls::calls(case)
}
pub(super) fn metadata(case: &Case<'_>) -> Result<(), String> {
    metadata::metadata(case)
}
pub(super) fn omissions(case: &Case<'_>) -> Result<(), String> {
    omissions::omissions(case)
}

pub(super) fn sdk() -> Result<SdkSourceRoot, String> {
    SdkSourceRoot::open(fixed_reference_root()?)
}

pub(super) fn proof_mutation(
    case: &Case<'_>,
    mutate: impl FnOnce(&mut serde_json::Value) -> Result<usize, String>,
) -> Result<(), String> {
    assertions::binding(case, "all-six typed reconstruction", |binding| {
        let stored = stored(binding)?;
        let mut value: serde_json::Value =
            serde_json::from_str(&stored.proof_json).map_err(|error| error.to_string())?;
        assert_eq!(
            serde_json::to_string(&value).map_err(|error| error.to_string())?,
            stored.proof_json
        );
        assert_eq!(
            mutate(&mut value)?,
            1,
            "exact declared proof mutation population"
        );
        let changed = serde_json::to_string(&value).map_err(|error| error.to_string())?;
        assert_ne!(changed, stored.proof_json);
        stored.proof_json = changed;
        Ok(())
    })
}

pub(super) fn stored(
    binding: &mut CanonicalLeafBindingEvidence,
) -> Result<&mut family::StoredFamily, String> {
    let ReferenceClosureCapture::Captured(capture) = &mut binding.reference_closure else {
        return Err("missing family".into());
    };
    let mut matches = capture
        .records
        .iter_mut()
        .filter(|row| family::key::matches(&row.key))
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        return Err("expected exactly one actual family row".into());
    }
    let row = matches.pop().ok_or("actual family row missing")?;
    match &mut row.disposition {
        SourceDisposition::StaticCommandFamilyVerified { family, .. } => Ok(family),
        _ => Err("missing typed family".into()),
    }
}

mod occurrence;
pub(super) fn occurrence(case: &Case<'_>) -> Result<(), String> {
    occurrence::occurrence(case)
}

pub(super) fn raw_copies(case: &Case<'_>) -> Result<(), String> {
    assertions::binding(case, "T2 requirement binding", |binding| {
        binding.t2.unbound_branches[0].condition.push('x');
        Ok(())
    })?;
    assertions::binding(case, "structured leaf candidates", |binding| {
        binding.structured.unbound_branches[0].condition.push('x');
        Ok(())
    })?;
    assertions::binding(case, "T2 requirement binding", |binding| {
        let before = binding.t2.unbound_branches.len();
        binding.t2.unbound_branches.remove(0);
        binding.structured.unbound_branches.remove(0);
        assert_eq!(binding.t2.unbound_branches.len() + 1, before);
        assert_eq!(binding.structured.unbound_branches.len() + 1, before);
        Ok(())
    })
}
