use super::{
    InvalidEvidence, ReferenceClosureV2, SCHEMA, SourceParents, ValidatedReferenceClosure,
    assemble, family, hash, model::ValidationOrigin,
};
use crate::source_closure::fixed_reference::SdkSourceRoot;

pub(in crate::source_closure) fn capture_sdk(
    p: &SourceParents<'_>,
    sdk: &SdkSourceRoot,
) -> Result<ValidatedReferenceClosure, InvalidEvidence> {
    let family = family::capture_sdk(p, sdk)?;
    assemble(p, &family, ValidationOrigin::ProvidedSdk)
}

pub(in crate::source_closure) fn validate_embedded(
    p: &SourceParents<'_>,
    stored: &ReferenceClosureV2,
) -> Result<ValidatedReferenceClosure, InvalidEvidence> {
    verify_schema(stored)?;
    let family = family::embedded(p, family::stored(stored)?)?;
    compare(stored, assemble(p, &family, ValidationOrigin::Embedded)?)
}

pub(in crate::source_closure) fn validate_sdk(
    p: &SourceParents<'_>,
    stored: &ReferenceClosureV2,
    sdk: &SdkSourceRoot,
) -> Result<ValidatedReferenceClosure, InvalidEvidence> {
    verify_schema(stored)?;
    let family = family::sdk(p, family::stored(stored)?, sdk)?;
    compare(stored, assemble(p, &family, ValidationOrigin::ProvidedSdk)?)
}

fn verify_schema(value: &ReferenceClosureV2) -> Result<(), InvalidEvidence> {
    if value.schema != SCHEMA {
        return Err(InvalidEvidence::Stored(
            "unsupported source reference schema; v2 required".into(),
        ));
    }
    Ok(())
}

fn compare(
    stored: &ReferenceClosureV2,
    validated: ValidatedReferenceClosure,
) -> Result<ValidatedReferenceClosure, InvalidEvidence> {
    if hash(stored)? != hash(&validated.value)? {
        return Err(InvalidEvidence::Stored(
            "reference closure differs from full reconstruction".into(),
        ));
    }
    Ok(validated)
}
