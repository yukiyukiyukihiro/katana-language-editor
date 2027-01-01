use crate::{
    FunctionalEditorHost, HostError,
    effects::HostEffectApplier,
    event_batch::{EventBatch, clipboard_context_test_support},
};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::text_surface::{TextSurfaceClipboardOperation, TextSurfaceEvent};

#[test]
fn known_ingest_command_is_a_noop_without_a_clipboard_backend() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("unchanged", true)?;
    let before = host.state();
    dispatch(
        &host,
        clipboard_context_test_support::selected_item("ingest_clipboard"),
    )?;

    assert_eq!(host.state(), before);
    assert!(host.shared().borrow().clipboard.backend_is_uninitialized());
    Ok(())
}

#[test]
fn unknown_command_is_rejected() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("unchanged", false)?;
    assert!(matches!(
        dispatch(
            &host,
            clipboard_context_test_support::selected_item("not_a_host_command")
        ),
        Err(HostError::UnsupportedEvent)
    ));
    Ok(())
}

#[test]
fn pending_copy_rejects_ingest_before_clipboard_read_and_preserves_state() -> Result<(), HostError>
{
    let host = FunctionalEditorHost::with_document("document", false)?.with_system_clipboard();
    host.shared()
        .borrow_mut()
        .clipboard
        .prepare_write("pending copy".into())?;
    let before = host.state();

    assert!(matches!(
        dispatch(
            &host,
            clipboard_context_test_support::selected_item("ingest_clipboard")
        ),
        Err(HostError::MixedExternalWrites)
    ));
    assert_eq!(host.state(), before);
    let state = host.shared();
    let mut state = state.borrow_mut();
    assert!(state.clipboard.has_pending_write());
    assert!(state.clipboard.backend_is_uninitialized());
    assert_eq!(state.clipboard.read_text()?, "pending copy");
    Ok(())
}

fn dispatch(host: &FunctionalEditorHost, batch: EventBatch) -> Result<(), HostError> {
    let state = host.shared();
    let (revision, projection) = {
        let current = state.borrow();
        (
            current.snapshot.revision(),
            current.latest_projection_revision,
        )
    };
    HostEffectApplier::apply_batch(&state, revision, projection, batch)
}

#[test]
fn copy_then_context_ingest_rolls_back_before_backend_access() -> Result<(), HostError> {
    let text = "document";
    let host = FunctionalEditorHost::with_document(text, false)?.with_system_clipboard();
    host.shared()
        .borrow_mut()
        .move_selection(ByteSelection::new(0, text.len()))?;
    let before = host.state();
    let mut batch = clipboard_context_test_support::selected_item("ingest_clipboard");
    batch.text.push(TextSurfaceEvent::ClipboardRequested {
        operation: TextSurfaceClipboardOperation::Copy,
        selection_start: 0,
        selection_end: text.len(),
    });
    assert!(matches!(
        dispatch(&host, batch),
        Err(HostError::MixedExternalWrites)
    ));
    assert_eq!(host.state(), before);
    let shared = host.shared();
    let state = shared.borrow();
    assert!(!state.clipboard.has_pending_write());
    assert!(state.clipboard.backend_is_uninitialized());
    Ok(())
}
