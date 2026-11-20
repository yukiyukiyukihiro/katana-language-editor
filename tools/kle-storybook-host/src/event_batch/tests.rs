use super::EventBatch;
use katana_ui_core::molecule::command_chrome::{
    CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};
#[path = "context_tests.rs"]
mod context_tests;
#[path = "notification_tests.rs"]
mod notification_tests;
use katana_ui_core::{
    atom::TextAreaEvent,
    text_surface::{TextSurfaceEvent, TextSurfaceHistoryOperation},
};

fn batch(
    text: Vec<TextSurfaceEvent>,
    toolbar: Vec<CommandChromeToolbarEvent>,
    search: Vec<katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent>,
) -> EventBatch {
    EventBatch {
        text,
        toolbar,
        search,
    }
}

fn toolbar_history(action_id: &str) -> CommandChromeToolbarEvent {
    CommandChromeToolbarEvent::CommandActivated {
        action_id: action_id.into(),
    }
}

#[test]
fn classifies_isolated_toolbar_and_text_undo_redo() {
    assert_eq!(
        batch(Vec::new(), vec![toolbar_history("undo")], Vec::new()).isolated_history_operation(),
        Some(TextSurfaceHistoryOperation::Undo)
    );
    assert_eq!(
        batch(
            vec![TextSurfaceEvent::HistoryRequested(
                TextSurfaceHistoryOperation::Redo
            )],
            Vec::new(),
            Vec::new(),
        )
        .isolated_history_operation(),
        Some(TextSurfaceHistoryOperation::Redo)
    );
}

#[test]
fn tolerates_only_non_editing_notifications_with_history() {
    let batch = batch(
        vec![
            TextSurfaceEvent::HistoryRequested(TextSurfaceHistoryOperation::Undo),
            TextSurfaceEvent::FocusChanged(true),
            TextSurfaceEvent::Scrolled {
                scroll_x: 0,
                scroll_y: 4,
            },
        ],
        vec![CommandChromeToolbarEvent::DropdownClosed {
            action_id: "undo".into(),
            reason:
                katana_ui_core::molecule::command_chrome::CommandChromeDropdownCloseReason::Escape,
        }],
        Vec::new(),
    );
    assert_eq!(
        batch.isolated_history_operation(),
        Some(TextSurfaceHistoryOperation::Undo)
    );
}

#[test]
fn rejects_edits_search_clipboard_and_duplicate_requests() {
    rejects_document_edits_and_clipboard();
    rejects_search_and_duplicate_requests();
}

fn rejects_document_edits_and_clipboard() {
    let history = TextSurfaceEvent::HistoryRequested(TextSurfaceHistoryOperation::Undo);
    let cases = [
        batch(
            vec![
                history.clone(),
                TextSurfaceEvent::TextArea(TextAreaEvent::Change("edit".into())),
            ],
            Vec::new(),
            Vec::new(),
        ),
        batch(
            vec![
                history.clone(),
                TextSurfaceEvent::SelectionChanged {
                    selection_start: 2,
                    selection_end: 2,
                },
            ],
            Vec::new(),
            Vec::new(),
        ),
    ];
    assert_rejected(&cases);
}

fn rejects_search_and_duplicate_requests() {
    let history = TextSurfaceEvent::HistoryRequested(TextSurfaceHistoryOperation::Undo);
    let cases = [
        batch(vec![history.clone()], Vec::new(), vec![
            katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent::Strip {
                event: katana_ui_core::molecule::structured::SearchControlStripEvent::SearchNavigationRequested {
                    direction: katana_ui_core::molecule::structured::SearchNavigationDirection::Next,
                },
            },
        ]),
        batch(
            vec![history.clone(), TextSurfaceEvent::ClipboardRequested {
                operation: katana_ui_core::text_surface::TextSurfaceClipboardOperation::Paste,
                selection_start: 0,
                selection_end: 0,
            }],
            Vec::new(),
            Vec::new(),
        ),
        batch(
            vec![history.clone(), history],
            Vec::new(),
            Vec::new(),
        ),
        batch(Vec::new(), vec![toolbar_history("undo"), toolbar_history("redo")], Vec::new()),
    ];
    assert_rejected(&cases);
}

fn assert_rejected(cases: &[EventBatch]) {
    assert!(
        cases
            .iter()
            .all(|batch| batch.isolated_history_operation().is_none())
    );
}

#[test]
fn floating_command_keeps_the_exact_semantic_action() {
    let command = CommandChromeToolbarEvent::CommandActivated {
        action_id: "heading1".into(),
    };
    let event = FloatingCommandToolbarEvent::Toolbar {
        event: command.clone(),
    };
    assert_eq!(EventBatch::command(&event), Some(command));
    assert_eq!(
        EventBatch::command(&FloatingCommandToolbarEvent::FocusRetained),
        None
    );
}

#[test]
fn only_document_or_command_actions_clear_error_notices() -> Result<(), crate::HostError> {
    let mut batch = EventBatch {
        text: Vec::new(),
        toolbar: Vec::new(),
        search: Vec::new(),
    };
    let host = crate::host::FunctionalEditorHost::new()?;
    let shared = host.shared();
    let state = shared.borrow();
    assert!(!batch.clears_error(&state));
    batch
        .toolbar
        .push(CommandChromeToolbarEvent::DropdownClosed {
            action_id: "code_block".into(),
            reason:
                katana_ui_core::molecule::command_chrome::CommandChromeDropdownCloseReason::Escape,
        });
    assert!(!batch.clears_error(&state));
    batch
        .toolbar
        .push(CommandChromeToolbarEvent::CommandActivated {
            action_id: "save".into(),
        });
    assert!(batch.clears_error(&state));
    Ok(())
}

#[test]
fn notification_only_history_observation_is_exact_and_nonempty() {
    notification_tests::assert_exact_and_nonempty();
}
