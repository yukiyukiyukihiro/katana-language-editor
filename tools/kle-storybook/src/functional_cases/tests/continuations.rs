use super::{CaseFixture, TestResult};
use crate::functional_cases::ORIGINAL;
use crate::functional_input::InputFailure;
use crate::functional_run::FunctionalRunState;
use crate::host_types::StorybookHost;
use katana_ui_core::egui::text_command_surface::{
    KucOpaqueTextSelectionContinuation, KucTextSelectionContinuationError,
};

#[test]
fn actual_locator_text_continuation_rejects_second_apply() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    let mut step = fixture
        .host
        .input_frame(FunctionalRunState::input(), |locator| {
            locator.begin_text_focus().map_err(InputFailure::TextFocus)
        })?;
    let mut input = FunctionalRunState::input();
    step.apply_to_raw_input_once(&mut input)?;
    assert_eq!(
        step.apply_to_raw_input_once(&mut input),
        Err(KucTextSelectionContinuationError::AlreadyApplied)
    );
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    Ok(())
}

#[test]
fn actual_locator_continuation_rejects_a_skipped_root_frame() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    let mut step = fixture
        .host
        .input_frame(FunctionalRunState::input(), |locator| {
            locator.begin_text_focus().map_err(InputFailure::TextFocus)
        })?;
    fixture.host.input_events(Vec::new())?;
    let mut input = FunctionalRunState::input();
    step.apply_to_raw_input_once(&mut input)?;
    let result = fixture.host.input_frame(input, |locator| {
        step.advance(locator).map_err(InputFailure::TextFocus)
    });
    assert!(matches!(
        result,
        Err(InputFailure::TextFocus(
            KucTextSelectionContinuationError::FrameDiscontinuity
        ))
    ));
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    Ok(())
}

#[test]
fn actual_locator_continuation_cannot_advance_on_component_root() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    let step = fixture
        .host
        .input_frame(FunctionalRunState::input(), |locator| {
            locator.begin_text_focus().map_err(InputFailure::TextFocus)
        })?;
    assert!(component_root_rejects(step)?);
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    Ok(())
}

fn component_root_rejects(
    step: KucOpaqueTextSelectionContinuation,
) -> Result<bool, Box<dyn std::error::Error>> {
    let mut component = StorybookHost::new()?;
    let mut step = Some(step);
    let mut result = None;
    let mut failure = None;
    let context = egui::Context::default();
    let output = context.run_ui(FunctionalRunState::input(), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            let mut callback =
                |locator: &katana_ui_core::egui::text_command_surface::KucInteractionLocator| {
                    result = Some(advance_other_root(&mut step, locator));
                };
            if let Err(error) = component.show_interactive_with_locator(ui, Some(&mut callback)) {
                failure.get_or_insert(error);
            }
        });
    });
    output.drop_without_applying_deltas();
    if let Some(error) = failure {
        return Err(error.into());
    }
    Ok(matches!(
        result.ok_or("root callback missing")?,
        Err(InputFailure::TextFocus(
            KucTextSelectionContinuationError::RootMismatch
        ))
    ))
}

fn advance_other_root(
    step: &mut Option<KucOpaqueTextSelectionContinuation>,
    locator: &katana_ui_core::egui::text_command_surface::KucInteractionLocator,
) -> Result<(), InputFailure> {
    let mut step = step.take().ok_or(InputFailure::MultipleRootPasses)?;
    step.apply_to_raw_input_once(&mut FunctionalRunState::input())
        .map_err(InputFailure::TextFocus)?;
    step.advance(locator)
        .map(|_| ())
        .map_err(InputFailure::TextFocus)
}

#[test]
fn shared_input_frame_discard_cannot_pass_by_ignoring_second_root() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    let context = fixture.host.functional_context()?;
    let result = fixture.host.input_frame(FunctionalRunState::input(), |_| {
        context.request_discard("continuation cannot hide another root pass");
        Ok(())
    });
    assert!(matches!(result, Err(InputFailure::MultipleRootPasses)));
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    Ok(())
}
