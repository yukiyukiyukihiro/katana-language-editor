#![cfg(test)]

use super::fixture::{Fixture, TestResult};
use crate::{
    host::{HostError, State},
    host_history::{HistoryBinding, HistoryOwner, HistoryTransitionError},
};
use katana_language_editor::editing::ByteSelection;
use std::fs;

#[test]
fn prepared_preview_refuses_unobserved_history_without_reserving_a_projection() -> TestResult {
    let host = crate::FunctionalEditorHost::new()?;
    let before = host.shared().borrow().clone();
    let binding = host.history_binding(uuid::Uuid::new_v4());
    assert!(matches!(
        host.prepare_history_preview(false, binding),
        Err(HostError::History(
            HistoryTransitionError::MissingObservation
        ))
    ));
    let shared = host.shared();
    let after = shared.borrow();
    assert_eq!(after.snapshot(), before.snapshot());
    assert_eq!(
        after.latest_projection_revision,
        before.latest_projection_revision
    );
    assert_eq!(after.history.undo_len(), before.history.undo_len());
    assert_eq!(after.history.redo_len(), before.history.redo_len());
    Ok(())
}

#[test]
fn prepared_preview_restores_same_root_and_drop_preserves_source() -> TestResult {
    let mut fixture = Fixture::observed_history()?;
    let binding = observed_binding(&fixture)?;
    let expected = fixture.host.shared().borrow().clone();
    let disk = fs::read(&fixture.path)?;
    let prepared = fixture.host.prepare_history_preview(false, binding)?;
    let target = prepared.target_snapshot().clone();
    let lease = prepared.issue_lease(&fixture.host)?;
    fixture
        .root
        .synchronize_with_lease(lease)
        .map_err(|error| format!("synchronize preview lease: {error:?}"))?;
    fixture
        .root
        .restore_ui_selection_once(&target.restore_request())
        .map_err(|error| format!("restore preview snapshot: {error:?}"))?;
    assert_eq!(
        fixture.root.ui_selection_before_input().snapshot(),
        Some(&target)
    );
    drop(prepared);
    assert_source_preserved(&fixture, &expected, &disk)
}

#[test]
fn prepared_preview_refuses_an_actual_other_host() -> TestResult {
    let fixture = Fixture::observed_history()?;
    let other = Fixture::observed_history()?;
    let prepared = fixture
        .host
        .prepare_history_preview(false, observed_binding(&fixture)?)?;
    assert!(matches!(
        prepared.issue_lease(&other.host),
        Err(HostError::HistoryDocumentChanged)
    ));
    Ok(())
}

#[test]
fn prepared_preview_refuses_an_advanced_source_projection() -> TestResult {
    let fixture = Fixture::observed_history()?;
    let prepared = fixture
        .host
        .prepare_history_preview(false, observed_binding(&fixture)?)?;
    fixture.host.allocate_projection_revision()?;
    assert!(matches!(
        prepared.issue_lease(&fixture.host),
        Err(HostError::StaleProjection)
    ));
    Ok(())
}

#[test]
fn prepared_preview_refuses_a_changed_source_selection() -> TestResult {
    let fixture = Fixture::observed_history()?;
    let prepared = fixture
        .host
        .prepare_history_preview(false, observed_binding(&fixture)?)?;
    fixture
        .host
        .shared()
        .borrow_mut()
        .move_selection(ByteSelection::new(0, 0))?;
    assert!(matches!(
        prepared.issue_lease(&fixture.host),
        Err(HostError::History(
            HistoryTransitionError::ObservedTargetMismatch
        ))
    ));
    Ok(())
}

fn observed_binding(fixture: &Fixture) -> TestResult<HistoryBinding> {
    let shared = fixture.host.shared();
    let state = shared.borrow();
    match &state.history {
        HistoryOwner::Observed(history) => Ok(history.binding()),
        HistoryOwner::Direct(_) => Err("fixture did not create observed history".into()),
    }
}

fn assert_source_preserved(fixture: &Fixture, expected: &State, disk: &[u8]) -> TestResult {
    let shared = fixture.host.shared();
    let actual = shared.borrow();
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
