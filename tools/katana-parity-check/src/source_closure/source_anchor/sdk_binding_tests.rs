use crate::source_closure::{
    fingerprint::sha256_hex,
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    source_anchor_binding::SourceAnchorEvidence,
};

#[test]
fn sdk_authenticated_anchor_accepts_fixed_source_capture() -> Result<(), String> {
    let (mut source, _, _) = super::validation::tests::fixture_catalog()?;
    let root = fixed_reference_root()?;
    let sdk = SdkSourceRoot::open(root)?;
    for file in &mut source.files {
        file.sha256 = sha256_hex(&sdk.read(&file.path)?);
    }
    let bytes = source.publication_bytes()?;
    let evidence = SourceAnchorEvidence::capture(&source, &bytes, root)?;
    evidence.validate_sdk_authenticated(&source, &bytes, &sdk)
}

#[test]
fn sdk_authenticated_anchor_rejects_self_consistent_forged_fixture() -> Result<(), String> {
    let (source, bytes, catalog) = super::validation::tests::fixture_catalog()?;
    let evidence = SourceAnchorEvidence::Captured {
        catalog: Box::new(catalog),
    };
    evidence.validate(&source, &bytes)?;
    let root = fixed_reference_root()?;
    let sdk = SdkSourceRoot::open(root)?;
    let error = evidence
        .validate_sdk_authenticated(&source, &bytes, &sdk)
        .err()
        .ok_or("SDK accepted self-consistent forged source anchor fixture")?;
    assert!(
        error.contains("SDK-authenticated source differs"),
        "{error}"
    );
    Ok(())
}
