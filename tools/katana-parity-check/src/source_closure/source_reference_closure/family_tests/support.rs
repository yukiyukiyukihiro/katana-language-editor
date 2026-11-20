use super::super::{
    family,
    model::{ReferenceClosureCapture, SourceDisposition},
};
use crate::source_closure::{
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    requirement_reference_catalog::semantic_membership::canonical::{
        ValidationContext, tests::OpenFixture,
    },
};

pub(super) fn with_fixture(
    check: impl FnOnce(&OpenFixture, &ValidationContext) -> Result<(), String>,
) -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    check(&fixture, &context)
}

pub(super) fn positive(fixture: &OpenFixture, context: &ValidationContext) -> Result<(), String> {
    let binding = &fixture.binding;
    binding.validate_with_context(
        &fixture.source,
        &fixture.branches,
        &fixture.source_bytes,
        context,
    )?;
    let checked = binding.validate_sdk_with_context(
        &fixture.source,
        &fixture.branches,
        &fixture.source_bytes,
        &sdk()?,
        context,
    )?;
    checked.source_reference()?.require_sdk()?;
    checked.source_reference()?.require_binding(binding)
}

pub(super) fn sdk() -> Result<crate::source_closure::fixed_reference::SdkSourceRoot, String> {
    use crate::source_closure::fixed_reference::{SdkSourceRoot, fixed_reference_root};
    SdkSourceRoot::open(fixed_reference_root()?)
}

pub(super) fn stored(
    binding: &mut CanonicalLeafBindingEvidence,
) -> Result<&mut family::StoredFamily, String> {
    let ReferenceClosureCapture::Captured(value) = &mut binding.reference_closure else {
        return Err("fixture must be Captured".into());
    };
    let mut rows = value
        .records
        .iter_mut()
        .filter(|row| family::key::matches(&row.key));
    let row = rows
        .next()
        .ok_or("fixture must have one FileCommands row")?;
    if rows.next().is_some() {
        return Err("duplicate FileCommands fixture row".into());
    }
    match &mut row.disposition {
        SourceDisposition::StaticCommandFamilyVerified { family, .. } => Ok(family),
        _ => Err("fixture must have a typed static family".into()),
    }
}

pub(super) fn proof_mutation(
    binding: &mut CanonicalLeafBindingEvidence,
    mutate: impl FnOnce(&mut serde_json::Value) -> Result<(), String>,
) -> Result<(), String> {
    let family = stored(binding)?;
    let mut value: serde_json::Value =
        serde_json::from_str(&family.proof_json).map_err(|e| e.to_string())?;
    assert_eq!(
        serde_json::to_string(&value).map_err(|e| e.to_string())?,
        family.proof_json,
        "unmodified proof codec must not change bytes"
    );
    let before = family.proof_json.clone();
    mutate(&mut value)?;
    family.proof_json = serde_json::to_string(&value).map_err(|e| e.to_string())?;
    assert_ne!(family.proof_json, before, "non-noop proof mutation");
    Ok(())
}

pub(super) fn rejected(
    fixture: &OpenFixture,
    context: &ValidationContext,
    binding: &CanonicalLeafBindingEvidence,
) -> Result<(), String> {
    assert!(
        binding
            .validate_with_context(
                &fixture.source,
                &fixture.branches,
                &fixture.source_bytes,
                context
            )
            .is_err()
    );
    assert!(
        binding
            .validate_sdk_with_context(
                &fixture.source,
                &fixture.branches,
                &fixture.source_bytes,
                &sdk()?,
                context
            )
            .is_err()
    );
    Ok(())
}
