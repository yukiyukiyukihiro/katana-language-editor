use super::{HostError, ToolbarEvent};
use crate::{
    effects::HostEffectApplier,
    event_batch::EventBatch,
    host::{FunctionalEditorHost, State},
    search::SearchState,
    toolbar::ToolbarBuilder,
};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use katana_ui_core::molecule::{
    command_chrome::{CommandChromeToolbar, CommandChromeToolbarAction as Action},
    toolbar::{KeyCombo, ToolbarFocusState, ToolbarKeyInput},
};

pub(super) fn host() -> Result<FunctionalEditorHost, HostError> {
    let host = FunctionalEditorHost::with_document("cat cat Cat scatter", false)?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    seed_history(&mut state)?;
    state.search = Some(search_state());
    state.refresh_search()?;
    drop(state);
    Ok(host)
}

fn seed_history(state: &mut State) -> Result<(), HostError> {
    for text in ["cat cat Cat scatter!", "cat cat Cat scatter!!"] {
        let edit = EditTransaction::new(state.snapshot(), text, ByteSelection::new(7, 0))?;
        state.apply_transaction(edit)?;
    }
    state.undo()
}

pub(super) fn search_state() -> SearchState {
    SearchState {
        query: "cat".into(),
        replacement: "dog".into(),
        case_sensitive: true,
        whole_word: true,
        regex: true,
        validation_error: None,
        ..SearchState::default()
    }
}

fn molecule(host: &FunctionalEditorHost) -> CommandChromeToolbar {
    let shared = host.shared();
    let presentation = ToolbarBuilder::new(&shared.borrow()).build();
    let mut toolbar = CommandChromeToolbar::new();
    assert!(toolbar.synchronize_presentation(presentation));
    toolbar
}

pub(super) fn pair(host: &FunctionalEditorHost) -> Vec<ToolbarEvent> {
    let events = molecule(host).apply_action(Action::TriggerAccelerator {
        input: ToolbarKeyInput::new("f").command_or_control(),
        focus: ToolbarFocusState::new("editor"),
    });
    assert!(matches!(events.as_slice(), [
        ToolbarEvent::AcceleratorTriggered { action_id, combo },
        ToolbarEvent::CommandActivated { action_id: activated },
    ] if action_id.as_str() == "search" && activated == action_id
        && combo == &KeyCombo::command_or_control("f")));
    events
}

pub(super) fn plain(host: &FunctionalEditorHost) -> Vec<ToolbarEvent> {
    let events = molecule(host).apply_action(Action::activate("search"));
    assert!(
        matches!(events.as_slice(), [ToolbarEvent::CommandActivated { action_id }]
        if action_id.as_str() == "search")
    );
    events
}

pub(super) fn dispatch(
    host: &FunctionalEditorHost,
    toolbar: Vec<ToolbarEvent>,
) -> Result<(), HostError> {
    let shared = host.shared();
    let state = shared.borrow();
    let revision = state.snapshot().revision();
    let projection = state.latest_projection_revision;
    drop(state);
    HostEffectApplier::apply_batch(&shared, revision, projection, batch(toolbar))
}

pub(super) fn batch(toolbar: Vec<ToolbarEvent>) -> EventBatch {
    EventBatch {
        text: Vec::new(),
        search: Vec::new(),
        toolbar,
    }
}
