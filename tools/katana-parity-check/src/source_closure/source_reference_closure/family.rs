use super::{
    InvalidEvidence, SourceParents,
    model::{ReferenceClosureV2, SourceDisposition},
};
use crate::source_closure::{fixed_reference::SdkSourceRoot, static_command};
use std::sync::Arc;

mod context;
pub(super) mod key;
mod wire;
pub(super) use wire::StoredFamily;

pub(super) struct ValidatedFamily {
    value: StoredFamily,
    pub(super) checked: Arc<static_command::ValidatedFamilyCd>,
}

impl ValidatedFamily {
    pub(super) fn capture(&self) -> StoredFamily {
        self.value.clone()
    }
}

pub(super) fn capture_sdk(
    p: &SourceParents<'_>,
    sdk: &SdkSourceRoot,
) -> Result<ValidatedFamily, InvalidEvidence> {
    key::verify(p)?;
    let (value, checked) = context::with_context(p, |context| {
        let checked = static_command::derive_family_sdk(sdk, context)?;
        Ok((StoredFamily::from_verified(&checked)?, Arc::new(checked)))
    })?;
    Ok(ValidatedFamily { value, checked })
}

pub(super) fn embedded(
    p: &SourceParents<'_>,
    stored: &StoredFamily,
) -> Result<ValidatedFamily, InvalidEvidence> {
    key::verify(p)?;
    let (value, checked) = context::with_context(p, |context| {
        let checked = static_command::derive_family_embedded(stored.bundle()?, context)?;
        let expected = StoredFamily::from_verified(&checked)?;
        stored.compare(&expected)?;
        Ok((expected, Arc::new(checked)))
    })?;
    Ok(ValidatedFamily { value, checked })
}

pub(super) fn sdk(
    p: &SourceParents<'_>,
    stored: &StoredFamily,
    sdk: &SdkSourceRoot,
) -> Result<ValidatedFamily, InvalidEvidence> {
    embedded(p, stored)?;
    let expected = capture_sdk(p, sdk)?;
    stored.compare(&expected.value)?;
    Ok(expected)
}

pub(super) fn stored(value: &ReferenceClosureV2) -> Result<&StoredFamily, InvalidEvidence> {
    let families = value
        .records
        .iter()
        .filter_map(|row| match &row.disposition {
            SourceDisposition::StaticCommandFamilyVerified { family, .. }
                if key::matches(&row.key) =>
            {
                Some(family.as_ref())
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    match families.as_slice() {
        [family] => Ok(*family),
        _ => Err(InvalidEvidence::Stored(
            "exact FileCommands family was not captured once".into(),
        )),
    }
}

pub(super) fn resolve(
    reference: &crate::source_closure::requirement_binding::reference_roles::ReferenceKey,
    edge: &crate::source_closure::requirement_binding::reference_roles::PinnedRoleEvidence,
    view: &crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::ReferenceCatalogView,
    verified: &ValidatedFamily,
) -> Result<SourceDisposition, InvalidEvidence> {
    key::verify_edge(reference, edge)?;
    Ok(SourceDisposition::StaticCommandFamilyVerified {
        family: Box::new(verified.capture()),
        subject: key::subject(view)?,
    })
}
