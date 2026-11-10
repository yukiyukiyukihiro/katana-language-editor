use crate::{
    ClipboardError, FunctionalEditorHost, HostError, effects::HostEffectApplier,
    event_batch::EventBatch,
};
use katana_language_editor::editing::EditingError;
use katana_ui_core::{
    atom::TextAreaEvent,
    molecule::command_chrome::CommandChromeToolbarEvent::CommandActivated,
    text_surface::{
        TextSurfaceClipboardOperation as ClipboardOperation, TextSurfaceEvent as Event,
        TextSurfaceHistoryOperation,
    },
};

#[path = "clipboard/batches.rs"]
mod batches;
#[path = "clipboard/image_aliases.rs"]
mod image_aliases;
#[path = "clipboard/image_ingest.rs"]
mod image_ingest;
#[path = "clipboard/image_io.rs"]
mod image_io;
#[path = "clipboard/image_rejections.rs"]
mod image_rejections;
#[path = "clipboard/image_settings.rs"]
mod image_settings;

#[test]
fn disabled_port_rejects_copy_cut_and_paste_with_typed_error() -> Result<(), HostError> {
    for operation in [
        ClipboardOperation::Copy,
        ClipboardOperation::Cut,
        ClipboardOperation::Paste,
    ] {
        let host = selected_host("text", false, 0, 4)?;
        let before = host.state();
        assert!(matches!(
            apply_text(&host, vec![clipboard_event(operation, 0, 4)]),
            Err(HostError::Clipboard(ClipboardError::Unconfigured))
        ));
        assert_eq!(host.state(), before);
    }
    Ok(())
}

#[test]
fn readonly_cut_and_paste_fail_but_copy_reports_unconfigured() -> Result<(), HostError> {
    for operation in [ClipboardOperation::Cut, ClipboardOperation::Paste] {
        let host = selected_host("text", true, 0, 4)?;
        let before = host.state();
        assert!(matches!(
            apply_text(&host, vec![clipboard_event(operation, 0, 4)]),
            Err(HostError::Editing(EditingError::ReadOnly))
        ));
        assert_eq!(host.state(), before);
    }
    let host = selected_host("text", true, 0, 4)?;
    let before = host.state();
    assert!(matches!(
        apply_text(&host, vec![clipboard_event(ClipboardOperation::Copy, 0, 4)]),
        Err(HostError::Clipboard(ClipboardError::Unconfigured))
    ));
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn invalid_utf8_range_is_rejected_before_clipboard_io() -> Result<(), HostError> {
    let host = selected_host("語", false, 0, 3)?;
    let before = host.state();
    assert!(matches!(
        apply_text(&host, vec![clipboard_event(ClipboardOperation::Copy, 0, 1)]),
        Err(HostError::Editing(EditingError::InvalidByteOffset {
            offset: 1,
            len: 3
        }))
    ));
    assert_eq!(host.state(), before);
    assert!(!host.shared().borrow().clipboard.has_pending_write());
    Ok(())
}

#[test]
fn mismatched_selection_is_stale_and_preserves_state() -> Result<(), HostError> {
    let host = selected_host("text", false, 0, 4)?;
    let before = host.state();
    assert!(matches!(
        apply_text(&host, vec![clipboard_event(ClipboardOperation::Copy, 1, 4)]),
        Err(HostError::StaleClipboardSelection)
    ));
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn empty_copy_and_cut_are_noops_without_backend_or_history() -> Result<(), HostError> {
    let host = selected_host("text", false, 2, 2)?.with_system_clipboard();
    let before = host.state();
    for operation in [ClipboardOperation::Copy, ClipboardOperation::Cut] {
        apply_text(&host, vec![clipboard_event(operation, 2, 2)])?;
        assert_eq!(host.state(), before);
    }
    let state = host.shared();
    let state = state.borrow();
    assert!(!state.clipboard.has_pending_write());
    Ok(())
}

#[test]
fn change_selection_then_undo_in_one_batch_restores_original_text() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("original", false)?;
    apply_text(
        &host,
        vec![
            Event::TextArea(TextAreaEvent::Change("changed".into())),
            Event::SelectionChanged {
                selection_start: 7,
                selection_end: 7,
            },
            Event::HistoryRequested(TextSurfaceHistoryOperation::Undo),
        ],
    )?;
    assert_eq!(
        host.state(),
        crate::DocumentState {
            text: "original".into(),
            selection: katana_language_editor::editing::ByteSelection::new(8, 8),
            revision: 3,
            read_only: false,
            dirty: true,
            undo_len: 0,
            redo_len: 1,
        }
    );
    Ok(())
}

fn selected_host(
    text: &str,
    read_only: bool,
    start: usize,
    end: usize,
) -> Result<FunctionalEditorHost, HostError> {
    let host = FunctionalEditorHost::with_document(text, read_only)?;
    move_selection(&host, start, end)?;
    Ok(host)
}

fn move_selection(host: &FunctionalEditorHost, start: usize, end: usize) -> Result<(), HostError> {
    apply_text(
        host,
        vec![Event::SelectionChanged {
            selection_start: start,
            selection_end: end,
        }],
    )
}

fn clipboard_event(operation: ClipboardOperation, start: usize, end: usize) -> Event {
    Event::ClipboardRequested {
        operation,
        selection_start: start,
        selection_end: end,
    }
}

fn apply_text(host: &FunctionalEditorHost, text: Vec<Event>) -> Result<(), HostError> {
    apply_batch(host, text, Vec::new())
}

fn apply_batch(
    host: &FunctionalEditorHost,
    text: Vec<Event>,
    commands: Vec<&str>,
) -> Result<(), HostError> {
    let state = host.shared();
    let (revision, projection) = {
        let current = state.borrow();
        (
            current.snapshot().revision(),
            current.latest_projection_revision,
        )
    };
    HostEffectApplier::apply_batch(
        &state,
        revision,
        projection,
        EventBatch {
            text,
            toolbar: commands
                .into_iter()
                .map(|action_id| CommandActivated {
                    action_id: action_id.into(),
                })
                .collect(),
            search: Vec::new(),
        },
    )
}
