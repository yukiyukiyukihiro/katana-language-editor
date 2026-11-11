use super::*;

type Captured = (
    KucUiSelectionSnapshot,
    kle_storybook_host::HistorySelectionPoint,
);
type Editor = EguiTextCommandSurfaceEditor<LeaseProvider>;

pub(super) fn run() -> TestResult {
    let host = FunctionalEditorHost::with_document("abcdef", false)?;
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let context = context();
    let initial = (
        capture(&context, &mut editor)?,
        host.capture_history_selection()?,
    );
    let moved = (
        press(&context, &mut editor, egui::Key::ArrowLeft)?,
        host.capture_history_selection()?,
    );
    assert_ne!(initial.0, moved.0);
    assert_eq!(host.state().text, "abcdef");
    cycle(&context, &mut editor, &host, &initial, &moved)?;
    assert_eq!(host.state().text, "abcdef");
    Ok(())
}

fn cycle(
    context: &egui::Context,
    editor: &mut Editor,
    host: &FunctionalEditorHost,
    initial: &Captured,
    moved: &Captured,
) -> TestResult {
    let mut timeline = EditingTimeline::new();
    timeline.checkpoint(initial);
    timeline.checkpoint(moved);
    let undo = timeline.undo(moved).ok_or("timeline had no undo state")?;
    assert_eq!(&undo, initial);
    let undone = restore_point(context, editor, host, &undo)?;
    let redo = timeline.redo(&undone).ok_or("timeline had no redo state")?;
    assert_eq!(&redo, moved);
    restore_point(context, editor, host, &redo)?;
    restore_point(context, editor, host, initial)?;
    restore_point(context, editor, host, initial)?;
    Ok(())
}

fn restore_point(
    context: &egui::Context,
    editor: &mut Editor,
    host: &FunctionalEditorHost,
    point: &Captured,
) -> TestResult<Captured> {
    let mut expected = host.state();
    host.restore_history_selection(&point.1, expected.revision)?;
    expected.selection = point.1.selection();
    restore(editor, &point.0)?;
    assert_eq!(observe(context, editor)?, point.0);
    assert_eq!(host.state(), expected);
    let next = observe(context, editor)?;
    assert_eq!(next, point.0);
    assert_eq!(host.state(), expected);
    Ok((next, host.capture_history_selection()?))
}
