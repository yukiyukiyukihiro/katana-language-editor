use super::super::{FIRST_TIME, NEXT_TIME, SEED, TestResult, input, render_frame};
use super::stage_identity::{Session, debug_error, draw_at};
use crate::root_runtime::StorybookGenericRootForwarder;
use katana_language_editor::editing::ByteSelection;
use katana_language_editor_egui::BoundInputSession;
use kle_storybook_host::{FunctionalEditorHost, HostError};

const DIRECT_UNDO_DELAY: f64 = 0.1;
const DIRECT_REDO_DELAY: f64 = 0.2;

pub(super) fn verify_direct_history() -> TestResult {
    let (host, mut editor, context) = super::super::fixture()?;
    render_frame(
        &context,
        &mut editor,
        input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
    )
    .map_err(std::io::Error::other)?;
    let source = host.state();
    let mut session = BoundInputSession::retained(*editor);
    let mut events = vec![egui::Event::Text("b".into())];
    events.extend(history_key(false));
    let result = complete(&host, &mut session, &context, NEXT_TIME, events)?;
    assert!(matches!(
        result,
        Err(kle_storybook_host::StandaloneHistoryError::Host(
            HostError::UnobservedTerminalHistory
        ))
    ));
    assert_eq!(host.state(), source);
    assert_roundtrip(&host, &mut session, &context)
}

fn assert_roundtrip(
    host: &FunctionalEditorHost,
    session: &mut Session,
    context: &egui::Context,
) -> TestResult {
    complete(
        host,
        session,
        context,
        NEXT_TIME + DIRECT_UNDO_DELAY,
        history_key(false),
    )??;
    let seed = host.state();
    assert_eq!(seed.text, SEED);
    assert_eq!(seed.selection, ByteSelection::new(0, SEED.len()));
    assert_eq!((seed.undo_len, seed.redo_len), (0, 1));
    complete(
        host,
        session,
        context,
        NEXT_TIME + DIRECT_REDO_DELAY,
        history_key(true),
    )??;
    let edited = host.state();
    assert_eq!(edited.text, "a");
    assert_eq!(edited.selection, ByteSelection::new(1, 1));
    assert_eq!((edited.undo_len, edited.redo_len), (1, 0));
    Ok(())
}

fn history_key(redo: bool) -> Vec<egui::Event> {
    let mut modifiers = egui::Modifiers::COMMAND;
    modifiers.shift = redo;
    crate::functional_run::FunctionalRunState::key(egui::Key::Z, modifiers)
}

fn complete(
    host: &FunctionalEditorHost,
    root: &mut Session,
    context: &egui::Context,
    time: f64,
    events: Vec<egui::Event>,
) -> TestResult<Result<(), kle_storybook_host::StandaloneHistoryError>> {
    let (scope, projection) =
        host.begin_standalone_input(root.begin_session().map_err(debug_error)?)?;
    root.synchronize_stage(projection).map_err(debug_error)?;
    let frame = draw_at(root, context, time, events)?;
    let mut dispatch = StorybookGenericRootForwarder::default();
    let bound = scope
        .forward(root.bind(frame, &mut dispatch).map_err(debug_error)?)
        .map_err(debug_error)?;
    assert!(bound.receipt().consumed_once());
    dispatch.into_evidence().map_err(debug_error)?;
    Ok(bound.complete().map(|_| ()))
}
