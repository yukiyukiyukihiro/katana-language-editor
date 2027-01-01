use super::super::branch_catalog::materialize_branch_catalog;
use super::super::source_action_binding::tests::fixture;
use super::*;

fn current_binding() -> Result<
    (
        CanonicalLeafBindingEvidence,
        SourceClosureArtifact,
        BranchCatalogArtifact,
    ),
    String,
> {
    let facts = fixture::actual_fixture().map_err(|error| error.to_string())?;
    let branches =
        materialize_branch_catalog(facts.root.clone(), &facts.state, &[], facts._fixture.path())?;
    let binding = CanonicalLeafBindingEvidence::build(&facts.source, &branches, &facts.state)?;
    Ok((binding, facts.source, branches))
}

#[test]
fn current_binding_roundtrips_and_validates() -> Result<(), String> {
    let (binding, source, branches) = current_binding()?;
    let encoded = serde_json::to_vec(&binding).map_err(|error| error.to_string())?;
    let decoded: CanonicalLeafBindingEvidence =
        serde_json::from_slice(&encoded).map_err(|error| error.to_string())?;

    assert_eq!(decoded.source_analysis_revision, SOURCE_ANALYSIS_REVISION);
    decoded.validate(&source, &branches)
}

#[test]
fn missing_source_analysis_revision_rejects_deserialization() -> Result<(), String> {
    let (binding, _, _) = current_binding()?;
    let mut value = serde_json::to_value(binding).map_err(|error| error.to_string())?;
    value
        .as_object_mut()
        .ok_or_else(|| "canonical binding must serialize as an object".to_string())?
        .remove("source_analysis_revision");

    assert!(serde_json::from_value::<CanonicalLeafBindingEvidence>(value).is_err());
    Ok(())
}

#[test]
fn missing_source_anchors_rejects_deserialization() -> Result<(), String> {
    let (binding, _, _) = current_binding()?;
    let mut value = serde_json::to_value(binding).map_err(|error| error.to_string())?;
    value
        .as_object_mut()
        .ok_or_else(|| "canonical binding must serialize as an object".to_string())?
        .remove("source_anchors");
    assert!(serde_json::from_value::<CanonicalLeafBindingEvidence>(value).is_err());
    Ok(())
}

#[test]
fn missing_branch_scopes_rejects_deserialization() -> Result<(), String> {
    let (binding, _, _) = current_binding()?;
    let mut value = serde_json::to_value(binding).map_err(|error| error.to_string())?;
    value
        .as_object_mut()
        .ok_or_else(|| "canonical binding must serialize as an object".to_string())?
        .remove("branch_scopes");
    assert!(serde_json::from_value::<CanonicalLeafBindingEvidence>(value).is_err());
    Ok(())
}

#[test]
fn not_captured_branch_scopes_always_block_release_completeness() -> Result<(), String> {
    let (binding, _, _) = current_binding()?;
    assert!(!binding.branch_scopes.is_captured());
    assert!(
        binding
            .release_completeness_errors()
            .iter()
            .any(|error| error.contains("branch scopes were not captured"))
    );
    Ok(())
}

#[test]
fn empty_not_captured_scope_reason_rejects_canonical_validation() -> Result<(), String> {
    let (mut binding, source, branches) = current_binding()?;
    binding.branch_scopes =
        super::super::branch_catalog::BranchScopeEvidence::NotCaptured { reason: " ".into() };
    assert!(matches!(binding.validate(&source, &branches),
        Err(error) if error.contains("not_captured branch scopes require a reason")
    ));
    Ok(())
}

#[test]
fn not_captured_source_anchors_always_block_release_completeness() -> Result<(), String> {
    let (binding, _, _) = current_binding()?;
    assert!(
        binding
            .release_completeness_errors()
            .iter()
            .any(|error| error.contains("source anchors were not captured"))
    );
    Ok(())
}

#[test]
fn changed_source_analysis_revision_rejects_before_layer_validation() -> Result<(), String> {
    let (binding, source, branches) = current_binding()?;
    let mut value = serde_json::to_value(binding).map_err(|error| error.to_string())?;
    for revision in [
        "kle.source-analysis.v2",
        "kle.source-analysis.v3",
        "kle.source-analysis.v4",
        "unknown",
    ] {
        value["source_analysis_revision"] = serde_json::json!(revision);
        let changed: CanonicalLeafBindingEvidence =
            serde_json::from_value(value.clone()).map_err(|error| error.to_string())?;
        assert!(matches!(
            changed.validate(&source, &branches),
            Err(error) if error.contains("unsupported source analysis revision")
        ));
    }
    Ok(())
}

#[test]
fn semantic_memberships_are_required_strict_and_not_defaulted() -> Result<(), String> {
    let (binding, _, _) = current_binding()?;
    let original = serde_json::to_value(binding).map_err(|e| e.to_string())?;
    for mutation in [
        serde_json::Value::Null,
        serde_json::json!({"unknown":{}}),
        serde_json::json!({"not_captured":{"reason":"fixture","extra":true}}),
    ] {
        let mut value = original.clone();
        value["semantic_memberships"] = mutation;
        assert!(serde_json::from_value::<CanonicalLeafBindingEvidence>(value).is_err());
    }
    let mut value = original;
    value
        .as_object_mut()
        .ok_or("binding must be object")?
        .remove("semantic_memberships");
    assert!(serde_json::from_value::<CanonicalLeafBindingEvidence>(value).is_err());
    Ok(())
}

#[test]
fn empty_semantic_not_captured_reason_is_rejected() -> Result<(), String> {
    let (mut binding, source, branches) = current_binding()?;
    binding.semantic_memberships =
        semantic::CanonicalMembershipEvidence::NotCaptured { reason: " ".into() };
    assert!(
        matches!(binding.validate(&source, &branches), Err(e) if e.contains("not_captured semantic"))
    );
    Ok(())
}
