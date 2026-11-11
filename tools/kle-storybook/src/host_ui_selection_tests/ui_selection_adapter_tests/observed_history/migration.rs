use super::*;
use fixture::Fixture;

#[test]
fn component_pre_ui_direct_history_migrates_without_an_extra_undo() -> TestResult {
    let fixture = Fixture::new()?;
    let direct = headless_edit(&fixture)?;
    let mut history = ObservedDocumentHistory::from_direct(
        direct,
        &fixture.initial,
        fixture.binding,
        fixture.initial_ui.clone(),
    )?;
    history.observe_before(
        START,
        &fixture.initial,
        fixture.binding,
        fixture.initial_ui.clone(),
    )?;
    assert_eq!(history.undo_len(&fixture.initial, fixture.binding)?, 1);
    let undo = history.plan_undo(&fixture.initial, fixture.binding)?;
    assert_headless_target(&undo, fixture.binding)?;
    let redo = undo.candidate().plan_redo(undo.result(), fixture.binding)?;
    assert_eq!(redo.result().text(), fixture.initial.text());
    assert_eq!(redo.ui_restore(), Some(&fixture.initial_ui));
    Ok(())
}

fn headless_edit(fixture: &Fixture) -> TestResult<DirectDocumentHistory> {
    let initial = DocumentSnapshot::new("a", ByteSelection::new(1, 1), 0, false)?;
    let mut direct = DirectDocumentHistory::new();
    let edit = EditTransaction::new(
        &initial,
        fixture.initial.text(),
        ByteSelection::new(fixture.initial.text().len(), fixture.initial.text().len()),
    )?;
    let edited = direct.apply(&initial, edit)?;
    assert_eq!(edited.revision(), fixture.initial.revision());
    Ok(direct)
}

fn assert_headless_target(
    undo: &kle_storybook_host::HistoryMovePlan,
    binding: HistoryBinding,
) -> TestResult {
    assert_eq!(undo.result().text(), "a");
    assert_eq!(undo.result().selection(), ByteSelection::new(1, 1));
    assert!(undo.ui_restore().is_none());
    assert_eq!(undo.candidate().undo_len(undo.result(), binding)?, 0);
    Ok(())
}
