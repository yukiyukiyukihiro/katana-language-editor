use crate::{FunctionalEditorHost, HostError, effects::HostEffectApplier, event_batch::EventBatch};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::{
    atom::TextAreaEvent, molecule::command_chrome::CommandChromeToolbarEvent,
    text_surface::TextSurfaceEvent,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn unsupported_toolbar_keeps_document_and_unconsumed_input_observation() -> TestResult {
    let host = FunctionalEditorHost::with_document("元⭐️", false)?;
    host.begin_history_input_document()?;
    let before = host.state();
    let changed_text = "編集⭐️";
    let batch = EventBatch {
        text: vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(changed_text.into())),
            selection(changed_text.len(), 0),
        ],
        toolbar: vec![unknown_action()],
        search: Vec::new(),
    };

    assert!(matches!(
        HostEffectApplier::apply_batch(&host.shared(), before.revision, 0, batch),
        Err(HostError::UnsupportedEvent)
    ));
    assert_eq!(host.state(), before);
    let observed = host
        .take_history_input_document()?
        .ok_or("input observation missing")?;
    assert_eq!(observed.text(), "元⭐️");
    assert_eq!(
        observed.selection(),
        ByteSelection::new("元⭐️".len(), "元⭐️".len())
    );
    Ok(())
}

#[test]
fn failed_second_batch_preserves_first_batch_document_observation_and_history() -> TestResult {
    let host = FunctionalEditorHost::with_document("元⭐️", false)?;
    host.begin_history_input_document()?;
    apply_first_batch(&host)?;

    let after_first = host.state();
    let second_text = "二⭐️";
    let second_batch = EventBatch {
        text: vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(second_text.into())),
            selection(second_text.len(), 0),
        ],
        toolbar: vec![unknown_action()],
        search: Vec::new(),
    };
    assert!(matches!(
        HostEffectApplier::apply_batch(&host.shared(), after_first.revision, 0, second_batch),
        Err(HostError::UnsupportedEvent)
    ));
    assert_eq!(host.state(), after_first);
    let observed = host
        .take_history_input_document()?
        .ok_or("input observation missing")?;
    assert_eq!(observed.text(), "一⭐️");
    assert_eq!(observed.selection(), ByteSelection::new("一⭐️".len(), 0));
    assert_eq!(host.state().undo_len, 1);
    Ok(())
}

fn apply_first_batch(host: &FunctionalEditorHost) -> TestResult {
    let first_text = "一⭐️";
    let first_batch = EventBatch {
        text: vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(first_text.into())),
            selection(first_text.len(), 0),
        ],
        toolbar: Vec::new(),
        search: Vec::new(),
    };
    HostEffectApplier::apply_batch(&host.shared(), host.state().revision, 0, first_batch)?;
    assert_eq!(host.state().text, first_text);
    assert_eq!(host.state().undo_len, 1);
    Ok(())
}

fn selection(anchor: usize, focus: usize) -> TextSurfaceEvent {
    TextSurfaceEvent::SelectionChanged {
        selection_start: anchor,
        selection_end: focus,
    }
}

fn unknown_action() -> CommandChromeToolbarEvent {
    CommandChromeToolbarEvent::CommandActivated {
        action_id: "unknown-history-input-test-action".into(),
    }
}
