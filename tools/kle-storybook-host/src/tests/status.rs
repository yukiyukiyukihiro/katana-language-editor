use crate::{host::FunctionalEditorHost, projection::LeaseFactory};
use katana_language_editor::markdown::{MarkdownEditor, MarkdownOperation};
use katana_ui_core::molecule::StatusBarMode;

#[test]
fn status_projection_tracks_dirty_through_undo() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("語", false).map_err(|error| error.to_string())?;
    assert_status(&host, false)?;
    prepare_edit(&host)?;
    assert_status(&host, true)?;
    prepare_undo(&host)?;
    assert_status(&host, true)
}

fn prepare_edit(host: &FunctionalEditorHost) -> Result<(), String> {
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state
        .move_selection(katana_language_editor::editing::ByteSelection::new(0, 3))
        .map_err(|error| error.to_string())?;
    let transaction = MarkdownEditor::transform(state.snapshot(), MarkdownOperation::Bold)
        .map_err(|error| error.to_string())?;
    state
        .apply_transaction(transaction)
        .map_err(|error| error.to_string())
}

fn prepare_undo(host: &FunctionalEditorHost) -> Result<(), String> {
    host.shared()
        .borrow_mut()
        .undo()
        .map_err(|error| error.to_string())
}

fn assert_status(host: &FunctionalEditorHost, expected_dirty: bool) -> Result<(), String> {
    let state = host.state();
    if state.dirty != expected_dirty {
        return Err(format!("unexpected host dirty state: {}", state.dirty));
    }
    assert_status_descriptor(state.dirty, expected_dirty)?;
    assert_status_lease(host)
}

fn assert_status_descriptor(dirty: bool, expected_dirty: bool) -> Result<(), String> {
    let status = crate::status::StatusProjection::for_document(dirty, None);
    if status.mode_value() != StatusBarMode::MultiSegment {
        return Err("status projection is not multi-segment".to_owned());
    }
    let labels: Vec<&str> = status
        .segments()
        .iter()
        .map(|segment| segment.accessibility_label_text())
        .collect();
    let expected_label = if expected_dirty {
        "Unsaved changes"
    } else {
        "Unmodified"
    };
    if !labels.contains(&"Status message: Ready") || !labels.contains(&expected_label) {
        return Err(format!("unexpected status labels: {labels:?}"));
    }
    Ok(())
}

fn assert_status_lease(host: &FunctionalEditorHost) -> Result<(), String> {
    LeaseFactory::new(host)
        .issue(1)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[test]
fn storage_rejection_is_projected_without_hiding_unsaved_state() {
    let status = crate::status::StatusProjection::for_document(true, Some("Save rejected"));
    let labels: Vec<_> = status
        .segments()
        .iter()
        .map(|segment| segment.accessibility_label_text())
        .collect();
    assert_eq!(labels, ["Status message: Save rejected", "Unsaved changes"]);
}
