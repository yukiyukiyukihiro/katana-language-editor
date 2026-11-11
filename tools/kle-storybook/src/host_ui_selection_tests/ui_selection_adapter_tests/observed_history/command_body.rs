use super::*;
use fixture::Fixture;

#[test]
fn component_keeps_real_raw_ui_separate_from_markdown_command_body() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut separated = false;
    interaction::click_action_with_renderer(
        "heading1",
        katana_ui_core::egui::text_command_surface::KucInteractionActionClass::FloatingToolbar,
        |input| render(&mut fixture, input, &mut separated),
    )
    .map_err(std::io::Error::other)?;
    assert!(separated, "no real raw/command separation was captured");
    assert_eq!(fixture.host.state().text, "# seed");
    verify_reobserved(&mut fixture)?;
    Ok(())
}

fn verify_reobserved(fixture: &mut Fixture) -> TestResult {
    let next = super::refocus::current_document(fixture)?;
    assert_eq!(next.text(), "# seed");
    let undo = fixture.history.plan_undo(&next, fixture.binding)?;
    assert_eq!(undo.result().text(), fixture.initial.text());
    assert_eq!(undo.result().selection(), fixture.initial.selection());
    assert_eq!(undo.ui_restore(), Some(&fixture.initial_ui));
    Ok(())
}

fn render(
    fixture: &mut Fixture,
    mut input: egui::RawInput,
    separated: &mut bool,
) -> Result<EguiTextCommandSurfaceHostRootFrame, String> {
    input.time = Some(RAPID);
    let mut passes = capture::observe(
        &fixture.context,
        &mut fixture.editor,
        &fixture.host,
        input,
        false,
    )
    .map_err(|error| error.to_string())?;
    for pass in &passes {
        fixture
            .feed(RAPID, pass)
            .map_err(|error| error.to_string())?;
        if pass.input_document.text() != pass.after_document.text() {
            verify_pending(fixture, pass).map_err(|error| error.to_string())?;
            *separated = true;
        }
    }
    Ok(passes.pop().ok_or("input pass missing")?.frame)
}

fn verify_pending(fixture: &mut Fixture, pass: &capture::Pass) -> TestResult {
    let live = &pass.after_document;
    let noop = EditTransaction::new(live, live.text(), live.selection())?;
    assert_eq!(fixture.history.apply(live, fixture.binding, noop)?, *live);
    assert!(matches!(
        fixture
            .history
            .undo_len(&pass.after_document, fixture.binding),
        Err(HistoryTransitionError::MissingObservation)
    ));
    assert!(matches!(
        fixture
            .history
            .next_stable_observation_time(&pass.after_document, fixture.binding),
        Err(HistoryTransitionError::MissingObservation)
    ));
    Ok(())
}
