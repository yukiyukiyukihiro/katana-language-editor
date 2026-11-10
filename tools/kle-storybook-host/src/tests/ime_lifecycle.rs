use crate::{FunctionalEditorHost, HostError, effects::HostEffectApplier, event_batch::EventBatch};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::{
    atom::{TextAreaCompositionPhase as Phase, TextAreaCompositionState, TextAreaEvent},
    text_surface::TextSurfaceEvent as Event,
};

#[test]
fn ime_unit_telemetry_preserves_document_state() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("source", false)?;
    let before = host.state();
    for event in lifecycle() {
        apply(&host, vec![event])?;
        assert_eq!(host.state(), before);
    }
    apply(&host, lifecycle())?;
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn commit_and_change_require_final_selection_atomically() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("source", false)?;
    let before = host.state();
    let result = apply(
        &host,
        vec![
            commit(),
            Event::TextArea(TextAreaEvent::Change("changed".into())),
        ],
    );
    assert!(matches!(result, Err(HostError::MissingFinalSelection)));
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn authoritative_change_and_final_selection_apply_once() -> Result<(), HostError> {
    let host = FunctionalEditorHost::with_document("source", false)?;
    apply(
        &host,
        vec![
            commit(),
            Event::TextArea(TextAreaEvent::Change("authoritative".into())),
            Event::SelectionChanged {
                selection_start: 2,
                selection_end: 5,
            },
        ],
    )?;
    let after = host.state();
    assert_eq!(after.text, "authoritative");
    assert_eq!(after.selection, ByteSelection::new(2, 5));
    assert_eq!(after.undo_len, 1);
    assert_eq!(after.redo_len, 0);
    assert_eq!(after.revision, 2);
    Ok(())
}

fn lifecycle() -> Vec<Event> {
    vec![
        Event::TextArea(TextAreaEvent::ImeComposition(
            TextAreaCompositionState::new(Phase::Start, "preedit", 0),
        )),
        Event::TextArea(TextAreaEvent::ImeComposition(
            TextAreaCompositionState::new(Phase::Update, "updated preedit", 2),
        )),
        commit(),
        Event::CompositionCancelled,
    ]
}

fn commit() -> Event {
    Event::TextArea(TextAreaEvent::ImeCommit("different commit payload".into()))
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
