use super::{CommandChromeToolbarEvent, EventBatch};
use katana_ui_core::molecule::selection::{ContextMenuCloseReason, ContextMenuEvent};

#[test]
fn context_menu_keeps_unknown_commands_for_fail_closed_dispatch() {
    for id in ["bold", "code_rust", "unsupported_external_action"] {
        let event = ContextMenuEvent::ItemSelected {
            path: vec![2, 1],
            command: id.into(),
        };
        assert_eq!(
            EventBatch::context_command(&event),
            Some(CommandChromeToolbarEvent::CommandActivated {
                action_id: id.into()
            })
        );
    }
}

#[test]
fn context_menu_lifecycle_is_not_document_editing() {
    let events = [
        ContextMenuEvent::Closed {
            reason: ContextMenuCloseReason::Escape,
        },
        ContextMenuEvent::ItemHighlighted { path: vec![2] },
        ContextMenuEvent::ItemActivationBlocked { path: vec![2] },
        ContextMenuEvent::SubmenuOpened { path: vec![2] },
        ContextMenuEvent::SubmenuClosed { path: vec![2] },
        ContextMenuEvent::TypeAheadMatched {
            prefix: "b".into(),
            path: vec![2, 0],
        },
    ];
    for event in events {
        assert_eq!(EventBatch::context_command(&event), None);
    }
}
