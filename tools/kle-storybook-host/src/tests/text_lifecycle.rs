use crate::{FunctionalEditorHost, HostError, effects::HostEffectApplier, event_batch::EventBatch};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::{
    atom::{TextAreaEvent, TextAreaKeyChord, TextAreaResizeEvent},
    text_surface::{
        TextSurfaceClipboardOperation, TextSurfaceEvent as Event,
        TextSurfaceFocusRequestAcknowledgement, TextSurfaceFocusRequestToken,
        TextSurfaceScrollRequestAcknowledgement, TextSurfaceScrollRequestToken,
    },
};

#[test]
fn keyboard_and_scroll_notifications_do_not_change_document() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("日本語⭐️", false)?;
    let before = host.state();
    apply(&host, notifications())?;
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn ui_request_acknowledgements_do_not_change_document() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("日本語⭐️", false)?;
    let before = host.state();
    apply(
        &host,
        vec![
            Event::FocusRequestAcknowledged(TextSurfaceFocusRequestAcknowledgement {
                token: TextSurfaceFocusRequestToken::new("focus"),
                focused: true,
            }),
            Event::ScrollRequestAcknowledged(TextSurfaceScrollRequestAcknowledgement {
                token: TextSurfaceScrollRequestToken::new("scroll"),
                target_bounds: None,
                scroll_x: 0,
                scroll_y: 42,
            }),
        ],
    )?;
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn context_target_is_kuc_owned_and_does_not_recalculate_byte_selection() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("日本語⭐️", false)?;
    let before = host.state();
    apply(
        &host,
        vec![Event::ContextTargetRequested {
            selection: katana_ui_core::text_selection::UiTextSelectionRange::new(0, 1),
        }],
    )?;
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn newline_notification_and_change_create_one_history_entry() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("a", false)?;
    let mut events = notifications();
    events.push(Event::TextArea(TextAreaEvent::Change("a\n".into())));
    events.push(Event::SelectionChanged {
        selection_start: 2,
        selection_end: 2,
    });
    apply(&host, events)?;
    let state = host.state();
    assert_eq!(state.text, "a\n");
    assert_eq!(state.selection, ByteSelection::new(2, 2));
    assert_eq!(state.revision, 2);
    assert_eq!(state.undo_len, 1);
    Ok(())
}

#[test]
fn disconnected_clipboard_operation_returns_typed_error_without_mutation() -> Result<(), HostError>
{
    let host = FunctionalEditorHost::with_document("a", false)?;
    apply(
        &host,
        vec![Event::SelectionChanged {
            selection_start: 0,
            selection_end: 1,
        }],
    )?;
    let before = host.state();
    let result = apply(
        &host,
        vec![Event::ClipboardRequested {
            operation: TextSurfaceClipboardOperation::Copy,
            selection_start: 0,
            selection_end: 1,
        }],
    );
    assert!(matches!(
        result,
        Err(HostError::Clipboard(crate::ClipboardError::Unconfigured))
    ));
    assert_eq!(host.state(), before);
    Ok(())
}

fn notifications() -> Vec<Event> {
    vec![
        Event::TextArea(TextAreaEvent::KeyInput(TextAreaKeyChord::enter())),
        Event::TextArea(TextAreaEvent::InsertNewline),
        Event::TextArea(TextAreaEvent::FocusMove),
        Event::TextArea(TextAreaEvent::Resize(TextAreaResizeEvent {
            rows: 12,
            internal_scroll: true,
            width_delta: 0,
            height_delta: 1,
        })),
        Event::Scrolled {
            scroll_x: 0,
            scroll_y: 42,
        },
    ]
}

fn apply(host: &FunctionalEditorHost, text: Vec<Event>) -> Result<(), HostError> {
    let state = host.shared();
    let current = state.borrow();
    let revision = current.snapshot().revision();
    let projection = current.latest_projection_revision;
    drop(current);
    HostEffectApplier::apply_batch(
        &state,
        revision,
        projection,
        EventBatch {
            text,
            toolbar: Vec::new(),
            search: Vec::new(),
        },
    )
}
