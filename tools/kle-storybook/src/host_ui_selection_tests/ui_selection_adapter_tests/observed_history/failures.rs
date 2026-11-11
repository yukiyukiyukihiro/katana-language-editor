use super::*;
use fixture::Fixture;

#[test]
fn component_rejects_backward_time_and_wrong_binding_without_changing_history() -> TestResult {
    let mut fixture = Fixture::new()?;
    let last = fixture.step(RAPID, vec![egui::Event::Text("a".into())])?;
    let before = fixture
        .history
        .plan_undo(&last.after_document, fixture.binding)?;
    reject_binding(&mut fixture, &last.after_document)?;
    reject_time(&mut fixture, &last)?;
    let after = fixture
        .history
        .plan_undo(&last.after_document, fixture.binding)?;
    assert_eq!(after.result(), before.result());
    assert_eq!(after.ui_restore(), before.ui_restore());
    Ok(())
}

fn reject_binding(fixture: &mut Fixture, live: &DocumentSnapshot) -> TestResult {
    let mut wrong = fixture.binding;
    wrong.root = "ed5a7d5b-55ae-409a-b2aa-2b80387b7847".parse()?;
    assert!(matches!(
        fixture
            .history
            .observe_before(RAPID, live, wrong, fixture.initial_ui.clone()),
        Err(HistoryTransitionError::BindingMismatch)
    ));
    Ok(())
}

fn reject_time(fixture: &mut Fixture, last: &capture::Pass) -> TestResult {
    assert!(matches!(
        fixture.history.observe_before(
            START,
            &last.after_document,
            fixture.binding,
            last.after.snapshot().cloned().ok_or("after missing")?
        ),
        Err(HistoryTransitionError::Time(
            katana_language_editor::editing::HistoryTimeError::TimeWentBackwards
        ))
    ));
    Ok(())
}
