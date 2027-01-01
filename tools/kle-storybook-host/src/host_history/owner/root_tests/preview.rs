#![cfg(test)]

use super::fixture::{Fixture, TestResult};
use crate::{
    host::HostError,
    projection::LeaseFactory,
    search_navigation::rendered_root_tests::support::{render::render, transport::Dispatch},
};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use std::fs;

#[path = "preview/journal.rs"]
mod journal;

#[test]
fn history_preview_restores_the_retained_kuc_snapshot_without_source_mutation() -> TestResult {
    let mut fixture = Fixture::observed_history()?;
    let receipts = journal::seed(&fixture.host)?;
    let candidate = fixture.pending_candidate()?;
    let reserved = fixture.host.allocate_projection_revision()?;
    let source = fixture.host.shared().borrow().clone();
    let disk = fs::read(&fixture.path)?;
    let target = candidate
        .pending_history_restore
        .as_ref()
        .ok_or("candidate UI restore snapshot missing")?
        .clone();
    synchronize_preview(&mut fixture, &candidate, reserved)?;
    fixture
        .root
        .restore_ui_selection_once(&target.restore_request())
        .map_err(|error| format!("restore preview snapshot: {error:?}"))?;
    assert_eq!(
        fixture.root.ui_selection_before_input().snapshot(),
        Some(&target)
    );
    journal::assert_preserved(&fixture.host, &receipts);
    assert_source_unchanged(&fixture, &source, &disk)
}

fn synchronize_preview(
    fixture: &mut Fixture,
    candidate: &crate::host::State,
    reserved: u64,
) -> TestResult {
    let lease = LeaseFactory::new(&fixture.host).issue_history_preview(candidate, reserved)?;
    fixture
        .root
        .synchronize_with_lease(lease)
        .map_err(|error| format!("synchronize preview lease: {error:?}"))?;
    Ok(())
}

#[test]
fn history_preview_rejects_a_stale_reserved_projection() -> TestResult {
    let fixture = Fixture::observed_history()?;
    let candidate = fixture.pending_candidate()?;
    let stale = fixture.host.allocate_projection_revision()?;
    let _current = fixture.host.allocate_projection_revision()?;
    assert!(matches!(
        LeaseFactory::new(&fixture.host).issue_history_preview(&candidate, stale),
        Err(HostError::StaleProjection)
    ));
    Ok(())
}

#[test]
fn history_preview_refuses_a_snapshot_for_a_different_candidate_body() -> TestResult {
    let mut fixture = Fixture::observed_history()?;
    let mut candidate = fixture.pending_candidate()?;
    let reserved = fixture.host.allocate_projection_revision()?;
    let source = fixture.host.shared().borrow().clone();
    let disk = fs::read(&fixture.path)?;
    let target = candidate
        .pending_history_restore
        .as_ref()
        .ok_or("candidate UI restore snapshot missing")?
        .clone();
    change_candidate_body(&mut candidate)?;
    synchronize_preview(&mut fixture, &candidate, reserved)?;
    assert!(
        fixture
            .root
            .restore_ui_selection_once(&target.restore_request())
            .is_err()
    );
    assert_source_unchanged(&fixture, &source, &disk)
}

fn change_candidate_body(candidate: &mut crate::host::State) -> TestResult {
    let body = "wrong preview body";
    let transaction = EditTransaction::new(
        candidate.snapshot(),
        body,
        ByteSelection::new(body.len(), body.len()),
    )?;
    candidate.snapshot = transaction.apply(candidate.snapshot())?;
    Ok(())
}

#[test]
fn history_preview_rejects_document_input_before_source_io() -> TestResult {
    let mut fixture = Fixture::observed_history()?;
    let candidate = fixture.host.shared().borrow().clone();
    assert!(candidate.pending_history_restore.is_none());
    let reserved = fixture.host.allocate_projection_revision()?;
    let source = fixture.host.shared().borrow().clone();
    let disk = fs::read(&fixture.path)?;
    synchronize_preview(&mut fixture, &candidate, reserved)?;
    let before = fixture.root.ui_selection_before_input();
    assert!(before.snapshot().is_some());
    let (frame, _) = render(
        &fixture.context,
        &mut fixture.root,
        vec![egui::Event::Text("x".into())],
    )?;
    let mut dispatch = Dispatch;
    assert!(dispatch.forward(frame).is_err());
    assert_source_unchanged(&fixture, &source, &disk)
}

fn assert_source_unchanged(
    fixture: &Fixture,
    expected: &crate::host::State,
    disk: &[u8],
) -> TestResult {
    let actual = fixture.host.shared();
    let actual = actual.borrow();
    assert_eq!(actual.snapshot(), expected.snapshot());
    assert_eq!(actual.history.undo_len(), expected.history.undo_len());
    assert_eq!(actual.history.redo_len(), expected.history.redo_len());
    assert_eq!(
        actual.pending_history_restore,
        expected.pending_history_restore
    );
    assert_eq!(
        fixture.host.last_effect_error().as_deref(),
        Some("preserved notice")
    );
    drop(actual);
    assert_eq!(fs::read(&fixture.path)?, disk);
    Ok(())
}
