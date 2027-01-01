use std::collections::BTreeSet;

use super::super::super::{
    model::{Occurrence, SelectionOutcome, SemanticUnresolved},
    rows,
};
use super::{Fixture, include_canonical_path, read_files};
use crate::source_closure::{
    fixed_reference::SdkSourceRoot,
    source_requirement_alias_ledger::{
        REQUIREMENTS, ROOT_MANIFEST, RequirementSourceAliasLedger, SourceRootManifest,
    },
};

#[test]
fn relative_app_occurrences_keep_original_spans_and_use_only_admitted_sources() -> Result<(), String>
{
    let fixture = Fixture::load()?;
    assert_relative_app_occurrences(&fixture)?;
    assert_alias_sources_are_admitted(&fixture)?;
    Ok(())
}

fn assert_relative_app_occurrences(fixture: &Fixture) -> Result<(), String> {
    let expected = rows::collect(REQUIREMENTS)?
        .into_iter()
        .flat_map(|row| row.occurrences)
        .filter(|item| item.content.starts_with("app/"))
        .collect::<Vec<_>>();
    let actual = fixture
        .catalog
        .rows
        .iter()
        .flat_map(|row| &row.occurrences)
        .filter(|item| item.content.starts_with("app/"))
        .collect::<Vec<_>>();
    assert!(!expected.is_empty());
    assert_eq!(actual.len(), expected.len());
    for (original, item) in expected.into_iter().zip(actual) {
        assert_app_occurrence(fixture, original, item)?;
    }
    assert!(
        fixture
            .closure
            .files
            .iter()
            .all(|file| !file.path.starts_with("app/"))
    );
    Ok(())
}

fn assert_app_occurrence(
    fixture: &Fixture,
    mut original: Occurrence,
    item: &Occurrence,
) -> Result<(), String> {
    if let Some(file) = &item.file {
        let selector = super::ReferenceSelector::parse(item).ok_or("missing file selector")?;
        assert_eq!(
            file.path,
            format!("crates/katana-ui/src/{}", selector.path())
        );
        assert!(
            fixture
                .closure
                .files
                .iter()
                .any(|entry| { entry.path == file.path && entry.sha256 == file.sha256 })
        );
        original.file = item.file.clone();
        original.candidates.clone_from(&item.candidates);
        original.selection = item.selection.clone();
        original.unresolved.clone_from(&item.unresolved);
    } else if item.selection == SelectionOutcome::FileSet {
        super::super::file_sets::assert_braced_app_sources(fixture, item)?;
        original.files.clone_from(&item.files);
        original.selection = SelectionOutcome::FileSet;
        original.unresolved = vec![SemanticUnresolved::ExecutionEffect];
    } else {
        original.selection = SelectionOutcome::Unsupported;
        original.unresolved = vec![SemanticUnresolved::PathNotAuthenticated];
    }
    assert_eq!(&original, item);
    Ok(())
}

fn assert_alias_sources_are_admitted(fixture: &Fixture) -> Result<(), String> {
    for alias in RequirementSourceAliasLedger::verified_alias_entries()? {
        assert!(
            fixture
                .closure
                .files
                .iter()
                .any(|file| file.path == alias.source_path)
        );
    }
    Ok(())
}

#[test]
fn every_manifest_file_root_is_admitted_exactly() -> Result<(), String> {
    let manifest = manifest()?;
    for path in &manifest.file_roots {
        let references = [
            path.clone(),
            format!("{path}:Owner::run"),
            format!("{path}::Owner::run"),
        ];
        assert_eq!(
            paths_for(&manifest, &references)?,
            BTreeSet::from([path.clone()])
        );
    }
    Ok(())
}

#[test]
fn every_manifest_directory_admits_direct_and_nested_full_paths() -> Result<(), String> {
    let manifest = manifest()?;
    for root in &manifest.directory_roots {
        let paths = [
            format!("{root}/direct.rs"),
            format!("{root}/nested/file.rs"),
        ];
        let references = paths
            .iter()
            .map(|path| format!("{path}::Owner::run"))
            .collect::<Vec<_>>();
        assert_eq!(paths_for(&manifest, &references)?, BTreeSet::from(paths));
    }
    Ok(())
}

#[test]
fn similar_roots_relative_suffixes_and_undeclared_sdk_paths_are_not_admitted() -> Result<(), String>
{
    let manifest = manifest()?;
    let mut rejected = vec![
        "app/action/process_authoring.rs".into(),
        "crates/katana-ui/src/app/action/undeclared.rs".into(),
        "crates/katana-ui/src/undeclared/file.rs".into(),
    ];
    for root in &manifest.directory_roots {
        rejected.extend([
            format!("{root}_sibling/file.rs"),
            format!("{root}.rs"),
            format!("prefix/{root}/file.rs"),
            format!("{root}/{{one,two}}.rs"),
        ]);
    }
    for path in &manifest.file_roots {
        rejected.extend([format!("{path}.rs"), format!("{path}/child.rs")]);
    }
    assert!(paths_for(&manifest, &rejected)?.is_empty());
    Ok(())
}

#[test]
fn admitted_missing_canonical_source_propagates_the_sdk_error() -> Result<(), String> {
    let manifest = manifest()?;
    let root = manifest
        .directory_roots
        .first()
        .ok_or("no directory root")?;
    let path = format!("{root}/missing-sdk-fixture-regression.rs");
    let paths = paths_for(&manifest, std::slice::from_ref(&path))?;
    assert_eq!(paths, BTreeSet::from([path.clone()]));
    let sdk = SdkSourceRoot::open_default()?;
    let error = sdk
        .read(&path)
        .err()
        .ok_or("regression path unexpectedly exists")?;
    assert_eq!(read_files(&sdk, paths).err(), Some(error));
    Ok(())
}

fn manifest() -> Result<SourceRootManifest, String> {
    serde_json::from_str(ROOT_MANIFEST).map_err(|error| error.to_string())
}

fn paths_for(
    manifest: &SourceRootManifest,
    references: &[String],
) -> Result<BTreeSet<String>, String> {
    let mut paths = BTreeSet::new();
    for reference in references {
        let occurrence = super::super::occurrence(reference)?;
        include_canonical_path(&mut paths, &occurrence, manifest);
    }
    Ok(paths)
}
