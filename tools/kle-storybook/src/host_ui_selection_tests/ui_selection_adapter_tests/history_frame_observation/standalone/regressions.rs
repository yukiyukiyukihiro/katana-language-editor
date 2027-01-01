use super::*;
use crate::functional_run::FunctionalRunState;

type Setup = (FunctionalEditorHost, StorybookHost, egui::Context);
const REDO_DELAY: f64 = 0.1;
const IDLE_DELAY: f64 = 1.1;
const IDLE_TERMINAL_DELAY: f64 = 1.2;

fn edited() -> TestResult<Setup> {
    let (host, mut editor, context) = fixture()?;
    observe_final(
        &context,
        &mut editor,
        &host,
        input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
    )?;
    assert_eq!(host.state().text, "a");
    Ok((host, editor, context))
}

fn terminal() -> Vec<egui::Event> {
    let mut events = vec![egui::Event::Text("b".into())];
    events.extend(FunctionalRunState::key(
        egui::Key::Z,
        egui::Modifiers::COMMAND,
    ));
    events
}

#[test]
fn standalone_terminal_redo_preserves_real_ab_end() -> TestResult {
    let (host, mut editor, context) = edited()?;
    observe_final(&context, &mut editor, &host, input(NEXT_TIME, terminal()))?;
    assert_document(&host, SEED, ByteSelection::new(0, SEED.len()), (0, 1));
    let redo = FunctionalRunState::key(
        egui::Key::Z,
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
    );
    observe_final(
        &context,
        &mut editor,
        &host,
        input(NEXT_TIME + REDO_DELAY, redo),
    )?;
    assert_document(&host, "ab", ByteSelection::new(2, 2), (1, 0));
    Ok(())
}

#[test]
fn standalone_focused_idle_then_terminal_undo_restores_a() -> TestResult {
    let (host, mut editor, context) = edited()?;
    observe_final(
        &context,
        &mut editor,
        &host,
        input(FIRST_TIME + IDLE_DELAY, Vec::new()),
    )?;
    observe_final(
        &context,
        &mut editor,
        &host,
        input(FIRST_TIME + IDLE_TERMINAL_DELAY, terminal()),
    )?;
    assert_document(&host, "a", ByteSelection::new(1, 1), (1, 1));
    Ok(())
}

#[test]
fn standalone_stale_projection_rejects_terminal_before_commit() -> TestResult {
    let (host, mut editor, context) = edited()?;
    let source = host.state();
    let (capture, _, completed) = draw(&context, &mut editor, input(NEXT_TIME, terminal()), false)?;
    LeaseProvider::new(host.clone()).advance_revision()?;
    let result = editor.finish_captured(capture, completed, None);
    let Err(error) = result else {
        return Err("stale projection was accepted".into());
    };
    assert!(error.to_string().contains("StaleProjection"));
    assert_eq!(host.state(), source);
    Ok(())
}

#[test]
fn standalone_dropped_frame_never_commits_and_does_not_keep_registration_open() -> TestResult {
    let (host, mut editor, context) = fixture()?;
    let source = host.state();
    let (capture, _, _) = draw(
        &context,
        &mut editor,
        input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
        false,
    )?;
    assert_eq!(host.state(), source);
    drop(capture);
    editor.projection.cancel_unforwarded();
    assert_eq!(host.state(), source);
    observe_final(
        &context,
        &mut editor,
        &host,
        input(NEXT_TIME, vec![egui::Event::Text("a".into())]),
    )?;
    assert_document(&host, "a", ByteSelection::new(1, 1), (1, 0));
    Ok(())
}

fn observe_final(
    context: &egui::Context,
    storybook: &mut StorybookHost,
    host: &FunctionalEditorHost,
    raw: egui::RawInput,
) -> TestResult {
    observe(context, storybook, host, raw, false).map(|_| ())
}

#[test]
fn standalone_direct_mixed_rejects_without_migration_and_direct_undo_still_works() -> TestResult {
    super::direct::verify_direct_history()
}

#[test]
fn standalone_terminal_undo_uses_the_live_artifact_path() -> TestResult {
    let (host, mut storybook, context) = edited()?;
    let directory = tempfile::tempdir()?;
    let mut raw = input(NEXT_TIME, terminal());
    support::set_viewport(&mut raw);
    let (root, artifact) = storybook.run_captured(
        &context,
        raw,
        false,
        Some((directory.path(), "terminal-undo")),
    )?;
    assert_eq!(
        root.input.as_ref().ok_or("missing presented input")?.text(),
        "ab"
    );
    assert_document(&host, SEED, ByteSelection::new(0, SEED.len()), (0, 1));
    let frame = root.with_artifact(artifact.ok_or("missing artifact")?);
    frame
        .validate_live_evidence()
        .map_err(std::io::Error::other)?;
    Ok(())
}

#[test]
fn standalone_artifact_storage_refusal_leaves_terminal_input_uncommitted() -> TestResult {
    let (host, mut storybook, context) = edited()?;
    let before = host.state();
    let directory = tempfile::tempdir()?;
    let blocked = directory.path().join("file");
    std::fs::write(&blocked, b"unchanged")?;
    let mut raw = input(NEXT_TIME, terminal());
    support::set_viewport(&mut raw);
    let Err(error) =
        storybook.run_captured(&context, raw, false, Some((&blocked, "terminal-undo")))
    else {
        return Err("blocked artifact was accepted".into());
    };
    use crate::host_types_runtime::host_workspace::diagnostics::PrimaryFailure;
    use crate::root_runtime::AppDomainError;
    let PrimaryFailure::Domain(AppDomainError::FunctionalAdapter(adapter)) = &error.0.primary
    else {
        return Err("artifact refusal did not preserve its cause".into());
    };
    assert!(adapter.artifact_io().is_some());
    assert_eq!(host.state(), before);
    assert_eq!(std::fs::read(&blocked)?, b"unchanged");
    Ok(())
}

fn assert_document(
    host: &FunctionalEditorHost,
    text: &str,
    selection: ByteSelection,
    counts: (usize, usize),
) {
    let state = host.state();
    assert_eq!(state.text, text);
    assert_eq!(state.selection, selection);
    assert_eq!((state.undo_len, state.redo_len), counts);
}
