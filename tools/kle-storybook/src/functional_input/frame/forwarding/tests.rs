use super::super::ObservedFrame;
use crate::functional_input::InputFailure;
use crate::functional_run::FunctionalRunState;
use crate::host_types::StorybookHost;
use serde_json::Value;
use std::{fs, path::Path};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
mod allocation;
mod integrity;
mod multipass;
mod search;

fn host() -> TestResult<(tempfile::TempDir, StorybookHost)> {
    let directory = tempfile::tempdir()?;
    fs::write(directory.path().join("document.md"), "日本語⭐️ / ☆\n")?;
    let host = StorybookHost::functional_workspace(directory.path())?;
    Ok((directory, host))
}

fn frame(host: &mut StorybookHost) -> Result<ObservedFrame<()>, InputFailure> {
    host.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))
}

fn read(directory: &Path, name: &str) -> TestResult<Value> {
    Ok(serde_json::from_slice(&fs::read(directory.join(name))?)?)
}

#[test]
fn actual_frame_sidecar_matches_kuc_manifest_and_pass_receipt() -> TestResult {
    let (_workspace, mut host) = host()?;
    let output = tempfile::tempdir()?;
    let frame = frame(&mut host)?;
    let receipts = frame.receipts.clone();
    frame.write_artifact(&host, output.path(), "proof")?;
    crate::artifact_integrity::ArtifactIntegrity::verify(output.path(), "proof")?;
    let sidecar = read(output.path(), "proof.forwarding.json")?;
    let manifest = read(output.path(), "proof.manifest.json")?;
    assert_eq!(sidecar["schema"], "kle.functional-frame-forwarding.v2");
    assert_eq!(sidecar["stage_id"], "proof");
    for field in ["png_sha256", "pixel_hash", "root_record_hash"] {
        assert_eq!(sidecar[field], manifest[field]);
    }
    let recorded = sidecar["pass_receipts"].as_array().ok_or("pass receipts")?;
    assert_eq!(recorded.len(), receipts.len());
    for (recorded, receipt) in recorded.iter().zip(&receipts) {
        assert_eq!(recorded["root_identity"], receipt.root_identity());
        assert_eq!(
            recorded["frame_serial"],
            receipt.forwarding_receipt().frame_serial()
        );
        assert_eq!(recorded["record_hash"], receipt.record_hash());
        assert_eq!(recorded["consumed_once"], true);
    }
    assert!(!fs::read(output.path().join("proof.png"))?.is_empty());
    Ok(())
}

#[test]
fn missing_and_duplicate_pass_receipts_reject_before_media_write() -> TestResult {
    let (_workspace, mut host) = host()?;
    let output = tempfile::tempdir()?;
    let mut missing = frame(&mut host)?;
    missing.receipts.clear();
    assert!(
        missing
            .write_artifact(&host, output.path(), "missing")
            .is_err()
    );
    let mut duplicate = frame(&mut host)?;
    let last = duplicate.receipts.last().ok_or("last pass")?.clone();
    duplicate.receipts.push(last);
    assert!(
        duplicate
            .write_artifact(&host, output.path(), "duplicate")
            .is_err()
    );
    assert_eq!(fs::read_dir(output.path())?.count(), 0);
    Ok(())
}

#[test]
fn foreign_pass_receipt_rejects_before_media_write() -> TestResult {
    let (_workspace, mut host) = host()?;
    let (_other_workspace, mut other) = self::host()?;
    let output = tempfile::tempdir()?;
    let mut candidate = frame(&mut host)?;
    candidate.receipts = frame(&mut other)?.receipts;
    assert!(
        candidate
            .write_artifact(&host, output.path(), "foreign")
            .is_err()
    );
    assert_eq!(fs::read_dir(output.path())?.count(), 0);
    Ok(())
}

#[test]
fn occupied_forwarding_record_is_not_replaced() -> TestResult {
    let (_workspace, mut host) = host()?;
    let output = tempfile::tempdir()?;
    fs::write(
        output.path().join("proof.forwarding.json"),
        "retained record",
    )?;
    assert!(
        frame(&mut host)?
            .write_artifact(&host, output.path(), "proof")
            .is_err()
    );
    assert_eq!(
        fs::read_to_string(output.path().join("proof.forwarding.json"))?,
        "retained record"
    );
    Ok(())
}

#[test]
fn actual_replacement_records_observed_document_before_and_after() -> TestResult {
    let (workspace, mut host) = host()?;
    let output = tempfile::tempdir()?;
    let record = replace_and_record(&mut host, output.path())?;
    let before = &record["host"]["before"];
    let after = &record["host"]["after"];
    assert_eq!(before["kind"], "text");
    assert_eq!(before["text"], "日本語⭐️ / ☆\n");
    assert_eq!(before["selection_anchor"], 0);
    assert_eq!(before["selection_focus"], 22);
    assert_eq!(before["undo_len"], 0);
    assert_eq!(after["text"], "置換⭐️");
    assert_eq!(after["selection_anchor"], 12);
    assert_eq!(after["selection_focus"], 12);
    assert_eq!(after["undo_len"], 1);
    assert_eq!(after["redo_len"], 0);
    assert_eq!(after["document_revision"], 2);
    assert_eq!(after["dirty"], true);
    assert_eq!(
        fs::read_to_string(workspace.path().join("document.md"))?,
        "日本語⭐️ / ☆\n"
    );
    Ok(())
}

fn replace_and_record(host: &mut StorybookHost, output: &Path) -> TestResult<Value> {
    host.input_focus_text()?;
    host.input_events(FunctionalRunState::select_all())?;
    let mut input = FunctionalRunState::input();
    input.events = vec![egui::Event::Text("置換⭐️".into())];
    let observed = host.input_observed_frame(input, |_| Ok(()))?;
    observed.write_artifact(host, output, "replacement")?;
    read(output, "replacement.forwarding.json")
}

#[test]
fn borrowed_owner_snapshot_is_a_typed_failure_not_a_fallback() -> TestResult {
    let (_workspace, host) = host()?;
    let owner = &host.workspace.as_ref().ok_or("workspace")?.owner;
    let _borrow = owner.try_borrow_mut()?;
    assert!(matches!(
        super::super::host_state::capture(owner),
        Err(InputFailure::Observation(_))
    ));
    Ok(())
}

#[test]
fn owner_document_switch_after_capture_rejects_media_without_another_ui_frame() -> TestResult {
    let (workspace, mut host) = host()?;
    let second = workspace.path().join("second.md");
    fs::write(&second, "second document")?;
    let observed = frame(&mut host)?;
    let output = tempfile::tempdir()?;
    host.workspace
        .as_ref()
        .ok_or("workspace")?
        .owner
        .try_borrow_mut()?
        .select_document(&second, kle_storybook_host::SelectionIntent::Foreground)?
        .binding_epoch?;
    let error = observed
        .write_artifact(&host, output.path(), "switched")
        .err()
        .ok_or("stale document witness accepted")?;
    assert!(matches!(
        error.downcast_ref::<InputFailure>(),
        Some(InputFailure::Observation(
            "host state changed after observed frame"
        ))
    ));
    assert_eq!(fs::read_dir(output.path())?.count(), 0);
    Ok(())
}
