use std::fs;

use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use crate::source_closure::{
    fingerprint::sha256_hex, fixed_reference::SdkSourceRoot, operational_lifecycle::run_cli,
};

#[test]
fn cli_authenticates_real_canonical_json_with_explicit_and_default_roots() -> Result<(), String> {
    let temp = FixtureBuilder::root()?;
    let (mut source, _, _) = super::super::validation::tests::fixture_catalog()?;
    let fixed_root = super::super::super::fixed_reference::fixed_reference_root()?;
    let sdk = SdkSourceRoot::open(fixed_root)?;
    for file in &mut source.files {
        file.sha256 = sha256_hex(&sdk.read(&file.path)?);
    }
    let closure_bytes = source.publication_bytes()?;
    let catalog = super::super::generation::CatalogGenerator::catalog_for_authenticated_source(
        &source,
        &closure_bytes,
        &sdk,
    )?;
    let source_path = temp.path().join("source-closure.json");
    let catalog_path = temp.path().join("catalog.json");
    fs::write(&source_path, closure_bytes).map_err(|error| error.to_string())?;
    fs::write(&catalog_path, canonical_json(&catalog)?).map_err(|error| error.to_string())?;

    /* WHY: 省略時はclone fallbackせず、compiled local rootに固定pin objectが必要。 */
    for explicit in [true, false] {
        run_validation(&catalog_path, &source_path, explicit.then_some(fixed_root))?;
    }
    Ok(())
}

#[test]
fn cli_rejects_self_consistent_forgery_at_sdk_authentication_stage() -> Result<(), String> {
    let temp = FixtureBuilder::root()?;
    let (source, closure_bytes, catalog) = super::super::validation::tests::fixture_catalog()?;
    super::super::validation::CatalogValidator::validate_embedded_catalog(
        &catalog,
        &source,
        &closure_bytes,
    )?;
    let catalog_path = temp.path().join("forged-catalog.json");
    let source_path = temp.path().join("source-closure.json");
    fs::write(&catalog_path, canonical_json(&catalog)?).map_err(|error| error.to_string())?;
    fs::write(&source_path, closure_bytes).map_err(|error| error.to_string())?;
    let fixed_root = super::super::super::fixed_reference::fixed_reference_root()?;

    for explicit in [true, false] {
        let error = run_validation(&catalog_path, &source_path, explicit.then_some(fixed_root))
            .err()
            .ok_or("forged catalog was accepted")?;
        assert!(
            error.contains("SDK-authenticated source differs"),
            "{error}"
        );
    }
    Ok(())
}

#[test]
fn duplicate_root_is_rejected_before_reading_input_files() {
    let arguments = vec![
        "validate-source-anchors".to_string(),
        "--catalog".to_string(),
        "missing-catalog".to_string(),
        "--source-closure".to_string(),
        "missing-closure".to_string(),
        "--katana-repo".to_string(),
        "one".to_string(),
        "--katana-repo".to_string(),
        "two".to_string(),
    ];
    assert!(matches!(
        run_cli(&arguments),
        Err(error) if error.contains("option --katana-repo must occur exactly once")
    ));
}

fn run_validation(
    catalog: &std::path::Path,
    source: &std::path::Path,
    root: Option<&std::path::Path>,
) -> Result<(), String> {
    let mut arguments = vec![
        "validate-source-anchors".to_string(),
        "--catalog".to_string(),
        catalog.display().to_string(),
        "--source-closure".to_string(),
        source.display().to_string(),
    ];
    if let Some(root) = root {
        arguments.extend(["--katana-repo".to_string(), root.display().to_string()]);
    }
    run_cli(&arguments)
}

fn canonical_json<T: serde::Serialize>(value: &T) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    Ok(bytes)
}
