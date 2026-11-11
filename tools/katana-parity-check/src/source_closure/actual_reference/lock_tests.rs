use std::fs;

use super::actual_reference_test_support::rewrite_input;
use super::operational_fixture::fixture;
use super::operational_test_support::{cleanup_dir, string_result, test_error};
use crate::capability_manifest::capability_manifest_test_fixtures::{
    FixtureBuilder, FixtureDirectory,
};
use crate::source_closure::{
    actual_reference::ActualReferenceVerifier,
    external_ui_dependency::ARCHIVE_EVIDENCE_PATH,
    fingerprint::sha256_hex,
    fixed_reference::create_test_fixed_reference_checkout,
    operational_input::{EvidenceRef, SourceClosureInput},
    operational_loader::SourceClosureInputLoaderVerifier,
};

const LOCK_EVIDENCE_PATH: &str = "provenance/external-ui/KatanA-Cargo.lock";

fn bind_owned_clone(
    fixture: &super::operational_fixture::Fixture,
) -> Result<
    (
        FixtureDirectory,
        crate::source_closure::operational_loader::VerifiedSourceClosureInput,
    ),
    Box<dyn std::error::Error>,
> {
    let owned_root = FixtureBuilder::root().map_err(test_error)?;
    let checkout = owned_root.path().join("katana");
    create_test_fixed_reference_checkout(&checkout).map_err(test_error)?;
    let verified = string_result(SourceClosureInputLoaderVerifier::load(&fixture.input_json))?;
    let binding = string_result(ActualReferenceVerifier::bind(&verified, &checkout))?;
    drop(binding);
    Ok((owned_root, verified))
}

#[test]
fn lock_is_read_from_sdk_after_owned_worktree_edit() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("external-ui-lock-sdk")?;
    let (owned_root, verified) = bind_owned_clone(&fixture)?;
    let checkout = owned_root.path().join("katana");
    let binding = string_result(ActualReferenceVerifier::bind(&verified, &checkout))?;
    let expected = fs::read(fixture.katana_root.join("Cargo.lock"))?;
    fs::write(checkout.join("Cargo.lock"), b"forged worktree lock\n")?;
    assert_eq!(binding.read_external_ui_lock()?, expected);
    cleanup_dir(fixture.root)?;
    Ok(())
}

fn update_external_evidence(
    input_json: &std::path::Path,
    edit: impl FnOnce(&mut SourceClosureInput) -> Result<(), Box<dyn std::error::Error>>,
) -> Result<
    crate::source_closure::operational_loader::VerifiedSourceClosureInput,
    Box<dyn std::error::Error>,
> {
    let mut input = string_result(SourceClosureInputLoaderVerifier::load(input_json))?
        .input()
        .clone();
    edit(&mut input)?;
    input.root.katana_external_ui_fingerprint =
        EvidenceRef::set_fingerprint(&input.root.evidence.katana_external_ui);
    rewrite_input(input_json, &input)?;
    string_result(SourceClosureInputLoaderVerifier::load(input_json))
}

#[test]
fn coherently_forged_lock_evidence_passes_loader_but_fails_sdk_binding()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("external-ui-lock-forged")?;
    let (owned_root, _) = bind_owned_clone(&fixture)?;
    let evidence_root = fixture.input_json.parent().ok_or("input has no parent")?;
    let forged = b"[package]\nname = \"forged\"\nversion = \"0.0.0\"\n";
    let verified = update_external_evidence(&fixture.input_json, |input| {
        let evidence = input
            .root
            .evidence
            .katana_external_ui
            .iter_mut()
            .find(|entry| entry.path == LOCK_EVIDENCE_PATH)
            .ok_or("fixture contains no lock evidence")?;
        evidence.sha256 = sha256_hex(forged);
        fs::write(evidence_root.join(&evidence.path), forged)?;
        Ok(())
    })?;
    let checkout = owned_root.path().join("katana");
    let binding = string_result(ActualReferenceVerifier::bind(&verified, &checkout))?;
    let error = binding
        .read_external_ui_lock()
        .err()
        .ok_or("forged raw lock and matching hash passed SDK comparison")?;
    assert!(error.contains("differs from evidence"), "{error}");
    cleanup_dir(fixture.root)?;
    Ok(())
}

#[test]
fn missing_lock_evidence_fails_binding_and_duplicate_fails_loader()
-> Result<(), Box<dyn std::error::Error>> {
    assert_missing_lock_evidence_fails_binding()?;
    assert_duplicate_lock_evidence_fails_loader()
}

fn assert_missing_lock_evidence_fails_binding() -> Result<(), Box<dyn std::error::Error>> {
    let missing_fixture = fixture("external-ui-lock-missing")?;
    let verified = update_external_evidence(&missing_fixture.input_json, |input| {
        input
            .root
            .evidence
            .katana_external_ui
            .retain(|entry| entry.path != LOCK_EVIDENCE_PATH);
        Ok(())
    })?;
    let owned_root = FixtureBuilder::root().map_err(test_error)?;
    let checkout = owned_root.path().join("katana");
    create_test_fixed_reference_checkout(&checkout).map_err(test_error)?;
    let binding = string_result(ActualReferenceVerifier::bind(&verified, &checkout))?;
    let error = binding
        .read_external_ui_lock()
        .err()
        .ok_or("missing lock evidence passed strict binding")?;
    assert!(
        error.contains("missing external UI lock evidence"),
        "{error}"
    );
    cleanup_dir(missing_fixture.root)?;
    Ok(())
}

fn assert_duplicate_lock_evidence_fails_loader() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("external-ui-lock-duplicate")?;
    let mut input = string_result(SourceClosureInputLoaderVerifier::load(&fixture.input_json))?
        .input()
        .clone();
    let mut entry = input
        .root
        .evidence
        .katana_external_ui
        .iter()
        .find(|entry| entry.path == LOCK_EVIDENCE_PATH)
        .ok_or("fixture contains no lock evidence")?
        .clone();
    entry.capture_id.push_str("::duplicate-lock-path");
    input.root.evidence.katana_external_ui.push(entry);
    input.root.katana_external_ui_fingerprint =
        EvidenceRef::set_fingerprint(&input.root.evidence.katana_external_ui);
    rewrite_input(&fixture.input_json, &input)?;
    let error = SourceClosureInputLoaderVerifier::load(&fixture.input_json)
        .err()
        .ok_or("duplicate evidence path unexpectedly passed the Loader")?;
    assert!(error.contains("evidence path reused"), "{error}");
    cleanup_dir(fixture.root)?;
    Ok(())
}

#[test]
fn coherently_forged_archive_evidence_fails_fixed_lock_binding()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("external-ui-archive-forged")?;
    let (owned_root, _) = bind_owned_clone(&fixture)?;
    let evidence_root = fixture.input_json.parent().ok_or("input has no parent")?;
    let forged = b"egui archive with a matching evidence digest and the wrong lock checksum";
    let verified = update_external_evidence(&fixture.input_json, |input| {
        add_forged_archive(input, evidence_root, forged)
    })?;
    let checkout = owned_root.path().join("katana");
    let binding = string_result(ActualReferenceVerifier::bind(&verified, &checkout))?;
    let error = binding
        .read_external_ui_lock()
        .err()
        .ok_or("archive with a matching evidence digest passed fixed lock comparison")?;
    assert!(
        error.contains("differs from fixed Cargo.lock checksum"),
        "{error}"
    );
    cleanup_dir(fixture.root)?;
    Ok(())
}

fn add_forged_archive(
    input: &mut SourceClosureInput,
    evidence_root: &std::path::Path,
    forged: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut entry = input
        .root
        .evidence
        .katana_external_ui
        .iter()
        .find(|entry| entry.path == LOCK_EVIDENCE_PATH)
        .ok_or("fixture contains no lock evidence")?
        .clone();
    entry.path = ARCHIVE_EVIDENCE_PATH.into();
    entry.capture_id.push_str("::egui-archive");
    entry.sha256 = sha256_hex(forged);
    fs::write(evidence_root.join(ARCHIVE_EVIDENCE_PATH), forged)?;
    input.root.evidence.katana_external_ui.push(entry);
    input
        .root
        .evidence
        .katana_external_ui
        .sort_by(|a, b| a.path.cmp(&b.path));
    Ok(())
}
