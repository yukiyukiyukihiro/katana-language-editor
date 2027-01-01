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

#[test]
fn collection_proof_for_static_only_fixture_keeps_publication_closed() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let manifest = static_only_manifest(&fixture)?;
    let evidence = &manifest.canonical_binding.semantic_memberships;
    let checked = ValidatedMembership::from_verified(evidence)?;
    let leaf = super::super::identity::canonical(&manifest)?;
    let source = &fixture.source_bytes;
    let branches = &fixture.branch_bytes;
    let proof =
        super::super::SemanticCollectionProof::issue(&checked, evidence, source, branches, &leaf)?;
    proof.verify_bytes(source, branches, &leaf)?;
    assert!(proof.verify_bytes(source, b"changed", &leaf).is_err());
    let publication = SemanticPublicationProof::issue(&checked, evidence, source, branches, &leaf);
    assert!(matches!(publication, Err(error) if error.contains("checker_required_coverage_open")));
    Ok(())
}

fn static_only_manifest(
    fixture: &OpenFixture,
) -> Result<crate::source_closure::artifact_model::LeafManifestArtifact, String> {
    let mut manifest = fixture.manifest()?;
    let CanonicalMembershipEvidence::Captured { catalog } =
        &mut manifest.canonical_binding.semantic_memberships
    else {
        return Err("capture missing".into());
    };
    // WHY: この単体検査は実行証跡だけが未収集の公開判定を再現する。
    catalog.membership_view.rows.clear();
    catalog.carry_forward_obligations.clear();
    catalog.open_obligations = vec!["behavior_and_execution_not_proven".into()];
    Ok(manifest)
}
