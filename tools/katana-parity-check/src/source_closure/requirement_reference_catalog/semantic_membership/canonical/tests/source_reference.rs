#![cfg(test)]

use super::*;
use crate::source_closure::source_reference_closure::ReferenceClosureCapture;

#[test]
fn source_reference_roundtrip_passes_both_upper_entries_before_tampering() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let bytes = serde_json::to_vec(&fixture.binding).map_err(|e| e.to_string())?;
    let binding: CanonicalLeafBindingEvidence =
        serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    assert_valid(&fixture, &binding, &fixture.source_bytes, &context)?;
    reject_source_bytes(&fixture, &binding, &context)?;
    let mut changed = binding.clone();
    changed.semantic_memberships = CanonicalMembershipEvidence::NotCaptured { reason: " ".into() };
    assert_rejected(
        &fixture,
        &changed,
        &fixture.source_bytes,
        &context,
        "not_captured semantic",
        "not_captured semantic",
    )?;
    super::reference_edges::reject_edge_mutations(&fixture, &binding, &context)
}

pub(super) fn assert_valid(
    fixture: &OpenFixture,
    binding: &CanonicalLeafBindingEvidence,
    bytes: &[u8],
    context: &ValidationContext,
) -> Result<(), String> {
    let embedded =
        binding.validate_with_context(&fixture.source, &fixture.branches, bytes, context)?;
    embedded.source_reference()?.require_binding(binding)?;
    let sdk = binding.validate_sdk_with_context(
        &fixture.source,
        &fixture.branches,
        bytes,
        &fixture.sdk,
        context,
    )?;
    sdk.source_reference()?.require_binding(binding)
}

pub(super) fn assert_rejected(
    fixture: &OpenFixture,
    binding: &CanonicalLeafBindingEvidence,
    bytes: &[u8],
    context: &ValidationContext,
    embedded: &str,
    sdk: &str,
) -> Result<(), String> {
    assert_error(
        binding.validate_with_context(&fixture.source, &fixture.branches, bytes, context),
        embedded,
        "embedded",
    );
    assert_error(
        binding.validate_sdk_with_context(
            &fixture.source,
            &fixture.branches,
            bytes,
            &fixture.sdk,
            context,
        ),
        sdk,
        "SDK",
    );
    Ok(())
}

fn assert_error<T>(result: Result<T, String>, expected: &str, entry: &str) {
    let actual = result.err();
    assert!(
        actual
            .as_ref()
            .is_some_and(|error| error.contains(expected)),
        "expected {entry} rejection {expected:?}, got {actual:?}"
    );
}

#[test]
fn missing_reference_field_and_not_captured_cannot_mint_source_authority() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    assert_valid(&fixture, &fixture.binding, &fixture.source_bytes, &context)?;
    let mut wire = serde_json::to_value(&fixture.binding).map_err(|e| e.to_string())?;
    wire.as_object_mut()
        .ok_or("not object")?
        .remove("reference_closure");
    assert!(serde_json::from_value::<CanonicalLeafBindingEvidence>(wire).is_err());
    let mut changed = fixture.binding.clone();
    changed.reference_closure = ReferenceClosureCapture::NotCaptured {
        reason: "explicit missing source".into(),
    };
    assert_rejected(
        &fixture,
        &changed,
        &fixture.source_bytes,
        &context,
        "not captured",
        "not captured",
    )
}

fn reject_source_bytes(
    fixture: &OpenFixture,
    binding: &CanonicalLeafBindingEvidence,
    context: &ValidationContext,
) -> Result<(), String> {
    let mut bytes = fixture.source_bytes.clone();
    bytes.push(b' ');
    assert_rejected(
        fixture,
        binding,
        &bytes,
        context,
        "source anchor catalog source-closure bytes hash mismatch",
        "catalog hashes or file set differ from authenticated closure inputs",
    )
}
