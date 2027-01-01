use super::super::model::SourceAnchorCatalog;
use super::validate;
use crate::source_closure::{fingerprint::sha256_hex, fixed_reference::SdkSourceRoot};

#[test]
fn fixed_root_catalog_round_trips_and_authenticates() -> Result<(), String> {
    let (mut source, _, _) = super::super::validation::tests::fixture_catalog()?;
    let root_path = super::super::super::fixed_reference::fixed_reference_root()?;
    let root = SdkSourceRoot::open(root_path)?;
    for file in &mut source.files {
        file.sha256 = sha256_hex(&root.read(&file.path)?);
    }
    let closure_bytes = source.publication_bytes()?;
    let catalog = super::super::generation::CatalogGenerator::catalog_for_authenticated_source(
        &source,
        &closure_bytes,
        &root,
    )?;
    let encoded = serde_json::to_vec(&catalog).map_err(|error| error.to_string())?;
    let decoded: SourceAnchorCatalog =
        serde_json::from_slice(&encoded).map_err(|error| error.to_string())?;
    validate(&decoded, &source, &closure_bytes, &root)?;
    super::super::validation::CatalogValidator::validate_embedded_catalog(
        &decoded,
        &source,
        &closure_bytes,
    )
}

#[test]
fn self_consistent_forgery_is_rejected_by_pinned_source_bytes() -> Result<(), String> {
    let (source, closure_bytes, catalog) = super::super::validation::tests::fixture_catalog()?;
    super::super::validation::CatalogValidator::validate_embedded_catalog(
        &catalog,
        &source,
        &closure_bytes,
    )?;
    let root_path = super::super::super::fixed_reference::fixed_reference_root()?;
    let root = SdkSourceRoot::open(root_path)?;
    let error = validate(&catalog, &source, &closure_bytes, &root)
        .err()
        .ok_or("fixture source was accepted as SDK-authenticated source")?;
    assert!(
        error.contains("SDK-authenticated source differs"),
        "{error}"
    );
    Ok(())
}

#[test]
fn embedded_validation_rejects_wrong_revision() -> Result<(), String> {
    let (source, source_bytes, catalog) = super::super::validation::tests::fixture_catalog()?;
    let mut wrong_revision = source.clone();
    wrong_revision.root.katana_revision = "different".into();
    assert_embedded_rejected(&catalog, &wrong_revision, &source_bytes)
}

#[test]
fn embedded_validation_rejects_wrong_alias_root() -> Result<(), String> {
    let (source, source_bytes, catalog) = super::super::validation::tests::fixture_catalog()?;
    let mut wrong_alias_root = source.clone();
    wrong_alias_root.root.requirement_source_aliases_fingerprint = "different".into();
    assert_embedded_rejected(&catalog, &wrong_alias_root, &source_bytes)
}

#[test]
fn embedded_validation_rejects_noncanonical_bytes() -> Result<(), String> {
    let (source, source_bytes, catalog) = super::super::validation::tests::fixture_catalog()?;
    let mut modified_bytes = source_bytes.clone();
    modified_bytes.push(b' ');
    assert_embedded_rejected(&catalog, &source, &modified_bytes)
}

fn assert_embedded_rejected(
    catalog: &SourceAnchorCatalog,
    source: &crate::source_closure::artifact_model::SourceClosureArtifact,
    bytes: &[u8],
) -> Result<(), String> {
    if super::super::validation::CatalogValidator::validate_embedded_catalog(catalog, source, bytes)
        .is_ok()
    {
        return Err("tampered embedded source was accepted".into());
    }
    Ok(())
}
