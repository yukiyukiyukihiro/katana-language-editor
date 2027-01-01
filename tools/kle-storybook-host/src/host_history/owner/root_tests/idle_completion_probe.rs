#![cfg(test)]

use super::{Fixture, TestResult, feed_idle};
use crate::{
    HistoryObservation, search_navigation::rendered_root_tests::support::transport::Dispatch,
};
use egui::{Event, ImeEvent};
use katana_language_editor::editing::DocumentSnapshot;
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;
use std::fs;

pub(super) struct Seed {
    document: DocumentSnapshot,
    ui: KucUiSelectionSnapshot,
    binding: crate::HistoryBinding,
    disk: Vec<u8>,
}

impl Seed {
    pub(super) fn capture(fixture: &Fixture) -> TestResult<Self> {
        Ok(Self {
            document: fixture.host.shared().borrow().snapshot().clone(),
            ui: fixture
                .editor
                .ui_selection_before_input()
                .snapshot()
                .cloned()
                .ok_or("focused idle seed missing")?,
            binding: fixture.binding,
            disk: fs::read(&fixture.path)?,
        })
    }

    pub(super) fn assert_before_preedit(&self, before: Option<KucUiSelectionSnapshot>) {
        assert_eq!(before.as_ref(), Some(&self.ui), "before IME composition");
    }
}

pub(super) fn cancel_after_manual_edit(
    fixture: &mut Fixture,
    dispatch: &mut Dispatch,
) -> TestResult {
    let document = fixture.host.shared().borrow().snapshot().clone();
    let disk = fs::read(&fixture.path)?;
    let observation = fixture.idle_observation(dispatch, empty_preedit())?;
    assert!(observation.snapshots().is_err());
    let (before, after) = observation.idle_snapshots()?;
    assert!(before.is_none() && after.is_some());
    feed_idle(fixture, observation)?;
    assert_manual_source_unchanged(fixture, &document, &disk)
}

pub(super) fn undo_and_verify(
    fixture: &mut Fixture,
    dispatch: &mut Dispatch,
    seed: &Seed,
) -> TestResult {
    assert_eq!(fixture.binding, seed.binding);
    fixture
        .host
        .restore_history_with_ui(false, fixture.binding, &mut fixture.editor)
        .map_err(|error| format!("completed idle Undo: {error}"))?;
    assert_restored(fixture, seed, "immediately after restore")?;
    /* WHY: 実復元後の同root receiptも照合し、UI snapshotのEqだけをroot認証にしない。 */
    let _closed = fixture.closed(dispatch, Vec::new())?;
    assert_restored(fixture, seed, "after the next rendered frame")
}

fn assert_restored(fixture: &Fixture, seed: &Seed, checkpoint: &str) -> TestResult {
    let state = fixture.host.state();
    assert_eq!(state.text, seed.document.text());
    assert_eq!(state.selection, seed.document.selection());
    assert_eq!((state.undo_len, state.redo_len), (0, 1));
    let shared = fixture.host.shared();
    let state = shared.borrow();
    assert!(state.pending_history_restore.is_none());
    assert!(state.history_input_document.is_none());
    drop(state);
    assert_eq!(fixture.binding, seed.binding);
    assert_eq!(
        fixture.editor.ui_selection_before_input().snapshot(),
        Some(&seed.ui),
        "{checkpoint}"
    );
    assert!(fixture.host.last_effect_error().is_none());
    assert_eq!(fs::read(&fixture.path)?, seed.disk);
    Ok(())
}

pub(super) fn require_stable_pair(observation: &HistoryObservation) -> TestResult {
    let (before, after) = observation.idle_snapshots()?;
    assert!(before.is_some() && after.is_some());
    observation.snapshots()?;
    Ok(())
}

fn assert_manual_source_unchanged(
    fixture: &Fixture,
    document: &DocumentSnapshot,
    disk: &[u8],
) -> TestResult {
    let shared = fixture.host.shared();
    let state = shared.borrow();
    assert_eq!(state.snapshot(), document);
    assert!(state.pending_history_restore.is_none());
    drop(state);
    assert_eq!(
        (fixture.host.state().undo_len, fixture.host.state().redo_len),
        (1, 0)
    );
    assert!(fixture.host.last_effect_error().is_none());
    assert_eq!(fs::read(&fixture.path)?, disk);
    Ok(())
}

fn empty_preedit() -> Vec<Event> {
    /* WHY: 本文のmanual編集を二重commitせず、実compositionの終了だけを入力する。 */
    vec![Event::Ime(ImeEvent::Preedit {
        text: String::new(),
        active_range_chars: None,
    })]
}
