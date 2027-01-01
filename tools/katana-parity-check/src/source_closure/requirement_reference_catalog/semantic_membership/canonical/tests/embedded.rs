use super::*;

#[test]
fn independent_embedded_and_sdk_keep_lock_authority_separate() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    f.validated(&context)?;
    f.binding.validate_sdk_with_context(
        &f.source,
        &f.branches,
        &f.source_bytes,
        &f.sdk,
        &context,
    )?;
    let mut forged = f.binding.semantic_memberships.clone();
    let CanonicalMembershipEvidence::Captured { catalog } = &mut forged else {
        return Err("capture missing".into());
    };
    catalog.references.cargo_lock_sha256 =
        crate::source_closure::fingerprint::sha256_hex(b"not SDK lock");
    catalog.cargo_lock_sha256 = catalog.references.cargo_lock_sha256.clone();
    catalog.reference_catalog_sha256 = super::super::identity::hash(&catalog.references)?;
    /* WHY: embeddedはlock metadataの相互一致しか主張しない。 */
    validate_embedded(&f.current(), &forged, &context)?;
    assert!(
        validate_sdk(
            &f.current(),
            &forged,
            SdkInputs {
                sdk: &f.sdk,
                archive: None
            },
            &context
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn external_unavailable_requires_exact_kind_specific_not_captured() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    let original =
        serde_json::to_value(&f.binding.semantic_memberships).map_err(|e| e.to_string())?;
    for kind in ["external_definition", "external_invocation"] {
        for mutation in [
            serde_json::json!({"captured":{"facts":[]}}),
            serde_json::json!({"not_captured":{"reason":"different"}}),
        ] {
            let mut value = original.clone();
            value["captured"]["catalog"]["typed_facts"][kind] = mutation;
            let evidence: CanonicalMembershipEvidence =
                serde_json::from_value(value).map_err(|e| e.to_string())?;
            assert!(validate_embedded(&f.current(), &evidence, &context).is_err());
        }
    }
    Ok(())
}
