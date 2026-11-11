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
    let result = editor.restore_ui_selection_once(&snapshot.restore_request());
    match frame.ui_selection_after_input().availability() {
        KucUiSelectionAvailability::FocusedEditable => {
            result.map_err(|error| format!("{error:?}"))?
        }
        KucUiSelectionAvailability::Unfocused => assert!(matches!(
            result,
            Err(HostUiSelectionRestoreError::Restore(
                KucUiSelectionRestoreError::Unavailable(KucUiSelectionAvailability::Unfocused)
            ))
        )),
        availability => return Err(format!("unexpected availability: {availability:?}").into()),
    }
    Ok(())
}
