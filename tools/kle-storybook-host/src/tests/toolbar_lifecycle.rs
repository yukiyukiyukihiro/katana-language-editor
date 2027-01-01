use crate::{FunctionalEditorHost, effects::HostEffectApplier, event_batch::EventBatch};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::molecule::{
    command_chrome::{CommandChromeDropdownCloseReason, CommandChromeToolbarEvent as Event},
    toolbar::KeyCombo,
};

#[test]
fn menu_focus_and_dismissal_do_not_edit_the_document() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("text", false).map_err(|error| error.to_string())?;
    let before = host.state();
    apply(&host, lifecycle())?;
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn accelerator_notification_does_not_apply_the_command_twice() -> Result<(), String> {
    let host = selected_document()?;
    apply(
        &host,
        vec![
            Event::AcceleratorTriggered {
                action_id: "bold".into(),
                combo: KeyCombo::new("B", Vec::new()),
            },
            Event::CommandActivated {
                action_id: "bold".into(),
            },
        ],
    )?;
    let state = host.state();
    assert_eq!(state.text, "**text**");
    assert_eq!(state.undo_len, 1);
    assert_eq!(state.revision, 2);
    Ok(())
}

#[test]
fn code_selection_and_dismissal_share_one_atomic_edit() -> Result<(), String> {
    let host = selected_document()?;
    let mut events = lifecycle();
    events.push(Event::DropdownItemActivated {
        action_id: "code_block".into(),
        item_id: "code_rust".into(),
    });
    events.extend(lifecycle());
    apply(&host, events)?;
    let state = host.state();
    assert_eq!(state.text, "```rust\ntext\n```");
    assert_eq!(state.undo_len, 1);
    assert_eq!(state.revision, 2);
    Ok(())
}

#[test]
fn unknown_dropdown_command_is_rejected_atomically() -> Result<(), String> {
    let host = selected_document()?;
    let before = host.state();
    let result = apply(
        &host,
        vec![Event::DropdownItemActivated {
            action_id: "unknown-menu".into(),
            item_id: "code_rust".into(),
        }],
    );
    assert!(result.is_err());
    assert_eq!(host.state(), before);
    Ok(())
}

fn selected_document() -> Result<FunctionalEditorHost, String> {
    let host =
        FunctionalEditorHost::with_document("text", false).map_err(|error| error.to_string())?;
    host.shared()
        .borrow_mut()
        .move_selection(ByteSelection::new(0, 4))
        .map_err(|error| error.to_string())?;
    Ok(host)
}

fn lifecycle() -> Vec<Event> {
    vec![
        Event::OverflowOpened,
        Event::FocusChanged {
            action_id: "code_block".into(),
        },
        Event::DropdownFocusChanged {
            action_id: "code_block".into(),
            item_id: "code_rust".into(),
        },
        Event::DropdownClosed {
            action_id: "code_block".into(),
            reason: CommandChromeDropdownCloseReason::Escape,
        },
    ]
}

fn apply(host: &FunctionalEditorHost, toolbar: Vec<Event>) -> Result<(), String> {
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
            text: Vec::new(),
            toolbar,
            search: Vec::new(),
        },
    )
    .map_err(|error| error.to_string())
}
