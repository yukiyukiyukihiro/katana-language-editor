#[path = "validation_tests_support.rs"]
mod support;
use super::super::model::{AnchorKind, AnchoredFile, SCHEMA, SourceAnchorCatalog};
use super::super::{generation::scan_aliases, scan::scan_file};
use super::expected_from_embedded_source;
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    edge_model::SourceClosureFile,
    fingerprint::sha256_hex,
    operational_input::FIXED_KATANA_REVISION,
    root_model::ManifestRoot,
    source_requirement_alias_ledger::{ALIAS_LEDGER, RequirementSourceAliasLedger},
};
use support::*;

const FIXTURE: &str = include_str!("fixtures/anchors.rs");

#[path = "owner_validation_tests.rs"]
mod owner_validation_tests;

pub(in crate::source_closure::source_anchor) fn fixture_catalog()
-> Result<(SourceClosureArtifact, Vec<u8>, SourceAnchorCatalog), String> {
    let (files, closure_files) = fixture_records()?;
    let root = fixture_root();
    let source = SourceClosureArtifact {
        root: root.clone(),
        profiles: Vec::new(),
        files: closure_files,
        external_ui_semantic_dependencies: Vec::new(),
        unresolved_edges: Vec::new(),
        source_derived_native_target: None,
        context_menu_target_manifest: None,
    };
    let source_bytes = source.publication_bytes()?;
    let catalog = SourceAnchorCatalog {
        schema: SCHEMA.into(),
        source_closure_sha256: sha256_hex(&source_bytes),
        root,
        alias_ledger_sha256: sha256_hex(ALIAS_LEDGER.as_bytes()),
        files,
    };
    Ok((source, source_bytes, catalog))
}

type FixtureRecords = (Vec<AnchoredFile>, Vec<SourceClosureFile>);

#[test]
fn catalog_reconstruction_rejects_removed_added_and_mutated_records() -> Result<(), String> {
    let (_, _, catalog) = fixture_catalog()?;
    assert!(same_catalog(&reconstruct(&catalog)?, &catalog)?);
    assert_removed_and_added_records_rejected(&catalog)?;
    assert_mutated_anchor_records_rejected(&catalog)?;
    Ok(())
}

#[test]
fn generation_alias_facts_roundtrip_through_authenticated_reconstruction() -> Result<(), String> {
    let (_, _, catalog) = fixture_catalog()?;
    assert!(
        catalog
            .files
            .iter()
            .flat_map(|file| &file.anchors)
            .all(|anchor| !anchor.requirement_id.is_empty())
    );
    assert!(same_catalog(&reconstruct(&catalog)?, &catalog)?);
    Ok(())
}

#[test]
fn reconstruction_rejects_embedded_source_root_and_alias_tampering() -> Result<(), String> {
    let (_, _, catalog) = fixture_catalog()?;

    let mut source_changed = catalog.clone();
    source_changed.files[0].source_utf8.push('x');
    assert!(reconstruct(&source_changed).is_err());

    let mut root_changed = catalog.clone();
    root_changed.root.katana_revision = "different".into();
    assert!(!same_catalog(&reconstruct(&root_changed)?, &root_changed)?);

    let mut alias_changed = catalog.clone();
    alias_changed.alias_ledger_sha256 = "different".into();
    assert!(!same_catalog(
        &reconstruct(&alias_changed)?,
        &alias_changed
    )?);

    Ok(())
}

#[test]
fn catalog_deserialization_rejects_unknown_fields() -> Result<(), String> {
    let (_, _, catalog) = fixture_catalog()?;
    let mut value = serde_json::to_value(catalog).map_err(|error| error.to_string())?;
    value["unexpected"] = serde_json::Value::Bool(true);
    assert!(serde_json::from_value::<SourceAnchorCatalog>(value).is_err());
    Ok(())
}
