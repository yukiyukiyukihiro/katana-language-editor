use super::super::operational_fixture::fixture;
use super::super::operational_test_support::{cleanup_dir, string_result};
use super::{LOCK_EVIDENCE_PATH, bind_owned_clone, update_external_evidence};
use crate::source_closure::actual_reference::ActualReferenceVerifier;
use crate::source_closure::external_ui_dependency::ARCHIVE_EVIDENCE_PATH;
use crate::source_closure::fingerprint::sha256_hex;
use crate::source_closure::operational_input::SourceClosureInput;
use std::fs;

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
