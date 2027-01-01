#![cfg(test)]

use super::*;
use katana_ui_core::egui::text_command_surface::{
    KucUiSelectionRestoreError, KucUiSelectionSnapshot,
};
use kle_storybook_host::{HistoryRestoreExecutionError, HistoryTransitionError};

#[path = "restore_execution/chrome.rs"]
mod chrome;
#[path = "restore_execution/helpers.rs"]
mod helpers;

#[test]
fn undo_and_redo_commit_real_observed_coalesced_history_without_writing_disk() -> TestResult {
    let mut fixture = Fixture::new_with_neighbor()?;
    helpers::prepare_ab(&mut fixture)?;
    let initial = fixture.initial_ui.clone();
    let prior_ui = helpers::before_snapshot(&fixture.editor)?;
    fixture
        .provider
        .restore_history_with_ui(false, fixture.binding, &mut fixture.editor)?;
    assert_restored(&fixture, "seed", (0, 1), &initial);
    chrome::assert_current_tab_retained(&mut fixture)?;
    assert_eq!(fixture.host.state().selection.range(), 0.."seed".len());
    fixture
        .provider
        .restore_history_with_ui(true, fixture.binding, &mut fixture.editor)?;
    assert_restored(&fixture, "ab", (1, 0), &prior_ui);
    chrome::assert_tab_dispatch_accepted(&mut fixture)?;
    fixture.original_disk()
}

#[test]
fn undo_alone_retains_tabs_and_dispatches_the_inactive_neighbor() -> TestResult {
    let mut fixture = Fixture::new_with_neighbor()?;
    helpers::prepare_ab(&mut fixture)?;
    fixture
        .provider
        .restore_history_with_ui(false, fixture.binding, &mut fixture.editor)?;
    assert_restored(&fixture, "seed", (0, 1), &fixture.initial_ui.clone());
    chrome::assert_tab_dispatch_accepted(&mut fixture)
}

fn assert_restored(
    fixture: &Fixture,
    text: &str,
    counts: (usize, usize),
    ui: &KucUiSelectionSnapshot,
) {
    let state = fixture.host.state();
    assert_eq!(state.text, text);
    assert_eq!((state.undo_len, state.redo_len), counts);
    assert_eq!(
        fixture.editor.ui_selection_before_input().snapshot(),
        Some(ui)
    );
}

#[test]
fn wrong_binding_is_rejected_before_source_mutation() -> TestResult {
    let mut fixture = Fixture::new()?;
    helpers::prepare_ab(&mut fixture)?;
    let before = fixture.host.state();
    let mut foreign = fixture.binding;
    foreign.document = "7f381df7-993a-4802-8a45-88976ae29669".parse()?;
    assert!(matches!(
        fixture
            .provider
            .restore_history_with_ui(false, foreign, &mut fixture.editor),
        Err(HistoryRestoreExecutionError::Host(HostError::History(
            HistoryTransitionError::BindingMismatch
        )))
    ));
    assert_eq!(fixture.host.state(), before);
    fixture.original_disk()
}

#[test]
fn pending_raw_input_is_rejected_without_consuming_it_or_committing_history() -> TestResult {
    let mut fixture = Fixture::new()?;
    helpers::prepare_ab(&mut fixture)?;
    fixture.host.begin_history_input_document()?;
    let before = fixture.host.state();
    assert!(matches!(
        fixture
            .provider
            .restore_history_with_ui(false, fixture.binding, &mut fixture.editor),
        Err(HistoryRestoreExecutionError::Host(
            HostError::PendingHistoryInput
        ))
    ));
    assert!(fixture.host.take_history_input_document()?.is_some());
    assert_eq!(fixture.host.state(), before);
    fixture.original_disk()
}

#[test]
fn foreign_root_returns_typed_error_after_rollback_and_preserves_source() -> TestResult {
    let mut fixture = Fixture::new_with_neighbor()?;
    helpers::prepare_ab(&mut fixture)?;
    let mut foreign = helpers::fresh_same_host_editor(&mut fixture)?;
    let before = fixture.host.state();
    let before_ui = helpers::before_snapshot(&foreign)?;
    assert!(matches!(
        fixture
            .provider
            .restore_history_with_ui(false, fixture.binding, &mut foreign),
        Err(HistoryRestoreExecutionError::Restore(
            KucUiSelectionRestoreError::DifferentRoot
        ))
    ));
    assert_eq!(fixture.host.state(), before);
    assert_eq!(
        foreign.ui_selection_before_input().snapshot(),
        Some(&before_ui)
    );
    chrome::assert_tab_dispatch_accepted_on(
        &fixture.context,
        &mut foreign,
        &fixture.provider,
        &fixture.owner,
    )?;
    fixture.original_disk()
}

#[test]
fn other_document_root_returns_terminal_rollback_rejection_without_source_commit() -> TestResult {
    let mut fixture = Fixture::new()?;
    helpers::prepare_ab(&mut fixture)?;
    helpers::renew_source_observation(&mut fixture)?;
    let other = FunctionalEditorHost::with_document("other document", false)?;
    let mut editor = LeaseProvider::new(other.clone())
        .editor()
        .map_err(helpers::adapter_error)?;
    capture(&fixture.context, &mut editor)?;
    let other_before = other.state();
    let before = fixture.host.state();
    let error = fixture
        .provider
        .restore_history_with_ui(false, fixture.binding, &mut editor)
        .err()
        .ok_or("foreign document restore unexpectedly succeeded")?;
    assert_terminal_rollback(error)?;
    assert_eq!(fixture.host.state(), before);
    assert_eq!(other.state(), other_before);
    fixture.original_disk()
}

fn assert_terminal_rollback(error: HistoryRestoreExecutionError) -> TestResult {
    let HistoryRestoreExecutionError::TerminalRollback { source, rollback } = error else {
        return Err(format!("expected terminal rollback, got {error:?}").into());
    };
    assert!(matches!(
        *source,
        HistoryRestoreExecutionError::Restore(KucUiSelectionRestoreError::DifferentRoot)
    ));
    assert!(matches!(
        *rollback,
        HistoryRestoreExecutionError::Restore(KucUiSelectionRestoreError::DifferentDocument)
    ));
    Ok(())
}
