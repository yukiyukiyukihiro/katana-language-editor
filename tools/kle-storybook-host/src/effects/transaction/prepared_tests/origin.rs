use super::{TestResult, assert_state_unchanged, dirty_file_state};
use crate::{
    HostError,
    effects::{BatchOptions, ObservationMode},
    event_batch::EventBatch,
};
use katana_ui_core::atom::TextAreaEvent;
use katana_ui_core::text_surface::{TextSurfaceEvent, TextSurfaceHistoryOperation};

#[test]
fn ui_root_refuses_direct_terminal_history_before_mutating_state() -> TestResult {
    let (_directory, _path, state) = dirty_file_state()?;
    let before = state.clone();
    let result = super::PreparedBatch::prepare_observed(
        &state,
        batch(vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change("replacement".into())),
            TextSurfaceEvent::SelectionChanged {
                selection_start: "replacement".len(),
                selection_end: "replacement".len(),
            },
            undo(),
        ]),
        None,
        super::SessionCandidate::Standalone,
        BatchOptions::for_ui_root(None, ObservationMode::NoObservation),
    );
    assert!(matches!(result, Err(HostError::UnobservedTerminalHistory)));
    assert_state_unchanged(&state, &before);
    Ok(())
}

#[test]
fn ui_root_refuses_mixed_edit_history_before_mutating_state() -> TestResult {
    let (_directory, _path, state) = dirty_file_state()?;
    let before = state.clone();
    let result = super::PreparedBatch::prepare_observed(
        &state,
        batch(vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change("replacement".into())),
            undo(),
        ]),
        None,
        super::SessionCandidate::Standalone,
        BatchOptions::for_ui_root(None, ObservationMode::NoObservation),
    );
    assert!(matches!(result, Err(HostError::MixedEditAndHistory)));
    assert_state_unchanged(&state, &before);
    Ok(())
}

fn undo() -> TextSurfaceEvent {
    TextSurfaceEvent::HistoryRequested(TextSurfaceHistoryOperation::Undo)
}

fn batch(text: Vec<TextSurfaceEvent>) -> EventBatch {
    EventBatch {
        text,
        toolbar: Vec::new(),
        search: Vec::new(),
    }
}
