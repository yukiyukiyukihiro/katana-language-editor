use super::*;
use crate::source_closure::artifact_model::LeafStatusRecord;
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::tests::OpenFixture;

#[test]
fn total_pure_enrichment_stays_available_but_open_and_not_captured_writer_never_opens_output()
-> Result<(), String> {
    let context = semantic::ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let validated = fixture.validated(&context)?;
    let mut manifest = fixture.manifest()?;
    let mapping = mapping_for_fixture(&fixture, &manifest)?;
    manifest.leafs = fixture.binding.enrich_leafs(&fixture.branches, &mapping)?;
    assert_eq!(
        manifest.leafs.len(),
        fixture.binding.structured.candidates.len()
    );
    let output = std::env::temp_dir().join(format!(
        "kle-stage-b-enriched-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_nanos()
    ));
    assert_publish_rejected(&output, &manifest, &validated, "reviewed_selection_absent")?;
    assert_uncaptured_membership_rejected(&output, &mut manifest, &fixture, &context)?;
    assert!(matches!(
        publish_enriched_manifest(&output, &manifest, &validated),
        Err(error) if error.contains("identity differs")
    ));
    assert!(!output.exists());
    Ok(())
}

fn mapping_for_fixture(
    fixture: &OpenFixture,
    manifest: &LeafManifestArtifact,
) -> Result<generic_interaction_mapping::GenericInteractionMapping, String> {
    let entries = fixture
        .binding
        .structured
        .candidates
        .iter()
        .map(|candidate| {
            let leaf = manifest
                .leafs
                .iter()
                .find(|leaf| leaf.source_candidate_fingerprint == candidate.identity_fingerprint)
                .ok_or("projected candidate missing")?;
            Ok(mapping_entry(candidate, leaf))
        })
        .collect::<Result<Vec<serde_json::Value>, String>>()?;
    serde_json::from_value(serde_json::json!({
        "schema":"generic-interaction-mapping-v2", "mappings":entries
    }))
    .map_err(|error| error.to_string())
}

fn mapping_entry(
    candidate: &crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate,
    leaf: &LeafStatusRecord,
) -> serde_json::Value {
    serde_json::json!({
        "source_candidate_fingerprint": leaf.source_candidate_fingerprint,
        "requirement_origin_span": leaf.requirement_origin.span,
        "source_branch_id": leaf.source_branches[0],
        "action_origin_id": leaf.action_origin_ids[0],
        "required_profile_ids": leaf.required_profile_ids,
        "interaction": "toolbar_activation", "visible_path": ["editor", "toolbar"],
        "state_preconditions": ["editable"], "kuc_component": "TextCommandSurface",
        "kle_public_show_signature": "EguiLanguageEditor::show", "kle_opaque_transit": "opaque-target",
        "declared_effect_kind": "in_process_host_effect",
        "semantic_evidence": [{
            "source_path": candidate.requirement_binding.source_path,
            "source_sha256": candidate.requirement_binding.source_sha256,
            "branch_id": candidate.requirement_binding.branch_id,
            "span_start_line": candidate.requirement_binding.span_start_line,
            "span_end_line": candidate.requirement_binding.span_end_line,
            "source_excerpt_sha256": candidate.requirement_binding.source_excerpt_sha256
        }]
    })
}

fn assert_publish_rejected(
    output: &std::path::Path,
    manifest: &LeafManifestArtifact,
    validated: &semantic::ValidatedMembership,
    message: &str,
) -> Result<(), String> {
    assert!(
        matches!(publish_enriched_manifest(output, manifest, validated), Err(error) if error.contains(message))
    );
    assert!(!output.exists());
    Ok(())
}

fn assert_uncaptured_membership_rejected(
    output: &std::path::Path,
    manifest: &mut LeafManifestArtifact,
    fixture: &OpenFixture,
    context: &semantic::ValidationContext,
) -> Result<(), String> {
    mark_uncaptured_parent(&mut manifest.canonical_binding);
    let mapping = mapping_for_fixture(fixture, manifest)?;
    manifest.leafs = manifest
        .canonical_binding
        .enrich_leafs(&fixture.branches, &mapping)?;
    let missing = manifest.canonical_binding.validate_with_context(
        &fixture.source,
        &fixture.branches,
        &fixture.source_bytes,
        context,
    )?;
    assert_publish_rejected(
        output,
        manifest,
        &missing,
        "semantic_memberships_not_captured",
    )
}

fn mark_uncaptured_parent(
    binding: &mut crate::source_closure::canonical_leaf_binding::CanonicalLeafBindingEvidence,
) {
    binding.semantic_memberships = semantic::CanonicalMembershipEvidence::NotCaptured {
        reason: "explicit unit fixture".into(),
    };
    binding.reference_closure =
        crate::source_closure::source_reference_closure::ReferenceClosureCapture::NotCaptured {
            reason: "explicit unit fixture has no captured semantic reference parent".into(),
        };
}
