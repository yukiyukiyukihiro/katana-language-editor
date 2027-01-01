#![cfg(test)]

use super::{Editor, EguiTextCommandSurfaceHostRootFrame, KucUiSelectionObservation, TestResult};
use super::{HostUiSelectionRestoreError, KucUiSelectionRestoreError};
use katana_ui_core::egui::text_command_surface::{
    KucUiSelectionAvailability, KucUiSelectionSnapshot,
};
use kle_storybook_host::{DocumentState, FunctionalEditorHost};

pub(super) fn refocus_and_restore(
    context: &egui::Context,
    editor: &mut Editor,
    host: &FunctionalEditorHost,
    before: &DocumentState,
) -> TestResult {
    let snapshot = super::capture(context, editor)?;
    editor
        .restore_ui_selection_once(&snapshot.restore_request())
        .map_err(super::debug_error)?;
    let after = host.state();
    assert_eq!(after.text, before.text);
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.dirty, before.dirty);
    assert_eq!(after.read_only, before.read_only);
    assert_eq!(
        (after.undo_len, after.redo_len),
        (before.undo_len, before.redo_len)
    );
    Ok(())
}

pub(super) fn restore_observed(
    editor: &mut Editor,
    previous: &KucUiSelectionSnapshot,
    before: &KucUiSelectionObservation,
    frame: &EguiTextCommandSurfaceHostRootFrame,
) -> TestResult {
    let snapshot = before
        .snapshot()
        .ok_or("synchronized observation had no snapshot")?;
    assert!(matches!(
        editor.restore_ui_selection_once(&previous.restore_request()),
        Err(HostUiSelectionRestoreError::Restore(
            KucUiSelectionRestoreError::DifferentDocument
        ))
    ));
    let after = frame.ui_selection_after_input();
    let focused = match after.availability() {
        KucUiSelectionAvailability::FocusedEditable => true,
        KucUiSelectionAvailability::Unfocused => false,
        availability => return Err(format!("unexpected availability: {availability:?}").into()),
    };
    assert_eq!(after.snapshot().is_some(), focused);
    restore_current_once(editor, snapshot)
}

fn restore_current_once(editor: &mut Editor, snapshot: &KucUiSelectionSnapshot) -> TestResult {
    let request = snapshot.restore_request();
    editor
        .restore_ui_selection_once(&request)
        .map_err(super::debug_error)?;
    let restored = editor.ui_selection_before_input();
    assert_eq!(
        restored.availability(),
        KucUiSelectionAvailability::FocusedEditable
    );
    assert_eq!(restored.snapshot(), Some(snapshot));
    assert!(matches!(
        editor.restore_ui_selection_once(&request),
        Err(HostUiSelectionRestoreError::Restore(
            KucUiSelectionRestoreError::DuplicateRequest
        ))
    ));
    Ok(())
}
