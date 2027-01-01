use super::*;
use fixture::Fixture;

#[test]
fn component_rapid_input_plan_restores_seed_and_real_ui() -> TestResult {
    let mut fixture = Fixture::new()?;
    fixture.step(START, vec![egui::Event::Text("a".into())])?;
    let last = fixture.step(RAPID, vec![egui::Event::Text("b".into())])?;
    let plan = fixture
        .history
        .plan_undo(&last.after_document, fixture.binding)?;
    assert_eq!(plan.result().text(), fixture.initial.text());
    assert_eq!(plan.result().selection(), fixture.initial.selection());
    assert_eq!(plan.ui_restore(), Some(&fixture.initial_ui));
    let redo = plan.candidate().plan_redo(plan.result(), fixture.binding)?;
    assert_eq!(redo.result().text(), "ab");
    assert_eq!(redo.result().selection(), last.after_document.selection());
    assert_eq!(redo.ui_restore(), last.after.snapshot());
    Ok(())
}

#[test]
fn component_focused_idle_plan_restores_stable_real_input_point() -> TestResult {
    let mut fixture = Fixture::new()?;
    let first = fixture.step(START, vec![egui::Event::Text("a".into())])?;
    let stable = fixture
        .history
        .next_stable_observation_time(&first.after_document, fixture.binding)?
        .ok_or("real input did not request stable reobservation")?;
    assert_eq!(stable, START + 1.0);
    fixture.step(stable, Vec::new())?;
    let last = fixture.step(LATER, vec![egui::Event::Text("b".into())])?;
    let plan = fixture
        .history
        .plan_undo(&last.after_document, fixture.binding)?;
    assert_eq!(plan.result().text(), "a");
    assert_eq!(plan.result().selection(), first.after_document.selection());
    assert_eq!(plan.ui_restore(), first.after.snapshot());
    assert_eq!(
        plan.candidate().undo_len(plan.result(), fixture.binding)?,
        1
    );
    Ok(())
}

#[test]
fn component_text_events_preserve_japanese_and_vs16_payload_and_selection() -> TestResult {
    const FIRST: &str = "日本語⭐️";
    const EXPECTED: &str = "日本語⭐️続き";
    let mut fixture = Fixture::new()?;
    fixture.step(START, vec![egui::Event::Text(FIRST.into())])?;
    let last = fixture.step(RAPID, vec![egui::Event::Text("続き".into())])?;
    assert_eq!(last.after_document.text(), EXPECTED);
    assert_eq!(
        last.after_document.selection(),
        ByteSelection::new(EXPECTED.len(), EXPECTED.len())
    );
    let undo = fixture
        .history
        .plan_undo(&last.after_document, fixture.binding)?;
    assert_eq!(undo.result().text(), fixture.initial.text());
    let redo = undo.candidate().plan_redo(undo.result(), fixture.binding)?;
    assert_eq!(redo.result().text(), EXPECTED);
    assert_eq!(redo.ui_restore(), last.after.snapshot());
    Ok(())
}
