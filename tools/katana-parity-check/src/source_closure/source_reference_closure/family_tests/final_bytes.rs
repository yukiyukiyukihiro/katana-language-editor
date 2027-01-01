use super::super::canonical_bytes;
use super::support::{positive, sdk, with_fixture};

#[test]
fn final_source_branch_leaf_and_binding_bytes_reject_drift_after_positive() -> Result<(), String> {
    with_fixture(|fixture, context| {
        positive(fixture, context)?;
        let validated = fixture.binding.validate_sdk_with_context(
            &fixture.source,
            &fixture.branches,
            &fixture.source_bytes,
            &sdk()?,
            context,
        )?;
        let reference = validated.source_reference()?;
        let branch = canonical_bytes(&fixture.branches).map_err(|e| e.to_string())?;
        let leaf = canonical_bytes(&fixture.manifest()?).map_err(|e| e.to_string())?;
        let seal = reference.bind_final_leaf(&fixture.source_bytes, &branch, &leaf)?;
        seal.require_sdk()?;
        seal.verify(&fixture.source_bytes, &branch, &leaf)?;
        for changed in 0..3 {
            let mut parts = [fixture.source_bytes.clone(), branch.clone(), leaf.clone()];
            parts[changed].push(b' ');
            assert!(seal.verify(&parts[0], &parts[1], &parts[2]).is_err());
        }
        binding_drift(reference, fixture, &branch)
    })
}

fn binding_drift(
    reference: &super::super::ValidatedReferenceClosure,
    fixture: &crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::tests::OpenFixture,
    branches: &[u8],
) -> Result<(), String> {
    let bytes = serde_json::to_vec(&fixture.binding).map_err(|e| e.to_string())?;
    reference.require_binding_bytes(&fixture.source_bytes, branches, &bytes)?;
    let mut changed = fixture.binding.clone();
    changed.source_analysis_revision.push('x');
    let changed = serde_json::to_vec(&changed).map_err(|e| e.to_string())?;
    assert!(
        reference
            .require_binding_bytes(&fixture.source_bytes, branches, &changed)
            .is_err()
    );
    let mut whitespace = bytes;
    whitespace.push(b' ');
    assert!(
        reference
            .require_binding_bytes(&fixture.source_bytes, branches, &whitespace)
            .is_err()
    );
    Ok(())
}

#[test]
fn embedded_token_cannot_impersonate_explicit_sdk_source_authority() -> Result<(), String> {
    with_fixture(|fixture, context| {
        positive(fixture, context)?;
        let embedded = fixture.validated(context)?;
        let reference = embedded.source_reference()?;
        reference.require_binding(&fixture.binding)?;
        assert!(reference.require_sdk().is_err());
        let branch = canonical_bytes(&fixture.branches).map_err(|e| e.to_string())?;
        let leaf = canonical_bytes(&fixture.manifest()?).map_err(|e| e.to_string())?;
        assert!(
            reference
                .bind_final_leaf(&fixture.source_bytes, &branch, &leaf)?
                .require_sdk()
                .is_err()
        );
        Ok(())
    })
}
