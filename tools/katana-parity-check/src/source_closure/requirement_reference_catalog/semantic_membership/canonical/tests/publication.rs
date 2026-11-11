use super::*;

#[test]
fn same_open_capture_passes_consistency_but_every_semantic_publication_proof_is_denied()
-> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    let validated = f.validated(&context)?;
    f.binding.validate_sdk_with_context(
        &f.source,
        &f.branches,
        &f.source_bytes,
        &f.sdk,
        &context,
    )?;
    f.binding
        .validate_projection(&f.branches, &f.binding.project_leafs(&f.branches)?)?;
    let manifest = f.manifest()?;
    let leaf = super::super::identity::canonical(&manifest)?;
    let error = validated
        .require_publication(&manifest.canonical_binding.semantic_memberships)
        .err()
        .ok_or("open became eligible")?;
    assert!(error.contains("reviewed_selection_absent"));
    assert!(
        validated
            .require_collection_ready(&manifest.canonical_binding.semantic_memberships)
            .is_err()
    );
    assert!(
        SemanticPublicationProof::issue(
            &validated,
            &manifest.canonical_binding.semantic_memberships,
            &f.source_bytes,
            &f.branch_bytes,
            &leaf
        )
        .is_err()
    );
    let mut changed = manifest.canonical_binding.semantic_memberships.clone();
    let CanonicalMembershipEvidence::Captured { catalog } = &mut changed else {
        return Err("capture missing".into());
    };
    catalog.open_obligations.clear();
    assert!(validated.require_identity(&changed).is_err());
    assert!(validated.require_collection_ready(&changed).is_err());
    Ok(())
}

#[test]
fn collection_policy_allows_only_the_exact_behavior_obligation() {
    assert!(
        super::super::publication_eligibility::collection_obligation_is_allowed(
            "behavior_and_execution_not_proven"
        )
    );
    assert!(
        !super::super::publication_eligibility::collection_obligation_is_allowed(
            "behavior_and_execution_not_proven_extra"
        )
    );
    assert!(
        !super::super::publication_eligibility::collection_obligation_is_allowed("unknown_reason")
    );
}

#[test]
fn not_captured_cannot_issue_a_publication_proof() -> Result<(), String> {
    let evidence = CanonicalMembershipEvidence::NotCaptured {
        reason: "explicit unit fixture".into(),
    };
    let validated =
        super::super::publication_eligibility::ValidatedMembership::not_captured(&evidence)?;
    assert!(
        matches!(validated.require_publication(&evidence), Err(e) if e.contains("semantic_memberships_not_captured"))
    );
    assert!(matches!(
        validated.require_collection_ready(&evidence),
        Err(e) if e.contains("semantic_memberships_not_captured")
    ));
    Ok(())
}
