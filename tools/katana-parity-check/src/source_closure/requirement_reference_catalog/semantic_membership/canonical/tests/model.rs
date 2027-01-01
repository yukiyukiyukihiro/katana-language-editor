use super::*;

#[test]
fn strict_semantic_envelope_rejects_missing_null_unknown_and_empty_reason() -> Result<(), String> {
    for text in [
        r#"{}"#,
        "null",
        r#"{"unknown":{}}"#,
        r#"{"not_captured":{"reason":"fixture","extra":1}}"#,
    ] {
        assert!(serde_json::from_str::<CanonicalMembershipEvidence>(text).is_err());
    }
    let missing = CanonicalMembershipEvidence::NotCaptured { reason: " ".into() };
    assert!(super::super::validate_view(&missing).is_err());
    Ok(())
}

#[test]
fn captured_catalog_all_fields_are_required_and_strict() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    let original =
        serde_json::to_value(&f.binding.semantic_memberships).map_err(|e| e.to_string())?;
    let keys = original["captured"]["catalog"]
        .as_object()
        .ok_or("catalog missing")?
        .keys()
        .cloned()
        .collect::<Vec<_>>();
    for key in keys {
        let mut changed = original.clone();
        changed["captured"]["catalog"]
            .as_object_mut()
            .ok_or("catalog missing")?
            .remove(&key);
        assert!(
            serde_json::from_value::<CanonicalMembershipEvidence>(changed).is_err(),
            "{key}"
        );
    }
    let mut changed = original;
    changed["captured"]["catalog"]["reviewed"] = serde_json::json!(true);
    assert!(serde_json::from_value::<CanonicalMembershipEvidence>(changed).is_err());
    Ok(())
}
