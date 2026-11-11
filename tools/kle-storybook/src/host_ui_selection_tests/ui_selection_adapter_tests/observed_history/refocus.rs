use super::*;
use fixture::Fixture;
use katana_ui_core::egui::text_command_surface::KucUiSelectionAvailability;

pub(super) fn current_document(fixture: &mut Fixture) -> TestResult<DocumentSnapshot> {
    let first = unfocused_pass(fixture)?;
    let mut continuation = first
        .frame
        .interaction_locator()
        .begin_text_selection()
        .map_err(|error| format!("refocus locator: {error:?}"))?;
    loop {
        let mut input = capture::input(RAPID, Vec::new());
        continuation
            .apply_to_raw_input_once(&mut input)
            .map_err(|error| format!("refocus input: {error:?}"))?;
        let pass = capture_pass(fixture, input)?;
        observe_selection(fixture, &pass)?;
        let Some(next) = continuation
            .advance(pass.frame.interaction_locator())
            .map_err(|error| format!("refocus advance: {error:?}"))?
        else {
            assert_eq!(
                pass.after.availability(),
                KucUiSelectionAvailability::FocusedEditable
            );
            return Ok(pass.after_document);
        };
        continuation = next;
    }
}

fn unfocused_pass(fixture: &mut Fixture) -> TestResult<capture::Pass> {
    let first = capture_pass(fixture, capture::input(RAPID, Vec::new()))?;
    assert_pending(fixture, &first);
    Ok(first)
}

fn assert_pending(fixture: &Fixture, pass: &capture::Pass) {
    assert_eq!(
        pass.after.availability(),
        KucUiSelectionAvailability::Unfocused
    );
    assert!(pass.after.snapshot().is_none());
    assert!(matches!(
        fixture
            .history
            .undo_len(&pass.after_document, fixture.binding),
        Err(HistoryTransitionError::MissingObservation)
    ));
}

fn capture_pass(fixture: &mut Fixture, input: egui::RawInput) -> TestResult<capture::Pass> {
    let mut passes = capture::observe(
        &fixture.context,
        &mut fixture.editor,
        &fixture.host,
        input,
        false,
    )?;
    assert_eq!(passes.len(), 1, "refocus needs a committed single pass");
    passes.pop().ok_or_else(|| "refocus pass missing".into())
}

fn observe_selection(fixture: &mut Fixture, pass: &capture::Pass) -> TestResult {
    assert_selection_only(pass);
    if let Some(before) = pass.before.snapshot().cloned() {
        fixture
            .history
            .observe_before(RAPID, &pass.before_document, fixture.binding, before)?;
    }
    match pass.after.snapshot().cloned() {
        Some(after) => fixture.history.observe_after(
            RAPID,
            &pass.input_document,
            &pass.after_document,
            fixture.binding,
            after,
        )?,
        None => assert_pending(fixture, pass),
    }
    Ok(())
}

fn assert_selection_only(pass: &capture::Pass) {
    assert_eq!(pass.before_document.text(), pass.after_document.text());
    assert_eq!(
        pass.before_document.revision(),
        pass.after_document.revision()
    );
    assert_eq!(pass.input_document.text(), pass.after_document.text());
    assert_eq!(
        pass.input_document.selection(),
        pass.after_document.selection()
    );
}
