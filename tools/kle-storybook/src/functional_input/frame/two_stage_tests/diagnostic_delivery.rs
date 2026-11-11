#![cfg(test)]

use super::{Fixture, TestResult};
use crate::diagnostic_pointer::{header_center, primary_click};
use crate::functional_input::InputFailure;
use crate::functional_run::{FunctionalRunError, FunctionalRunState};
use crate::host_types_runtime::host_workspace::diagnostics::WorkspaceDiagnosticConsumer;
use kle_storybook_host::GroupLifecycleAction;
use std::{rc::Rc, sync::Arc};
#[path = "diagnostic_delivery/verification.rs"]
mod verification;
#[path = "diagnostic_delivery/writer.rs"]
mod writer;

struct FailureCase {
    fixture: Fixture,
    target: egui::Pos2,
    group: String,
    frame_number: u64,
    log: std::path::PathBuf,
    counts: std::rc::Rc<writer::Counts>,
}

#[test]
fn actual_callback_and_failed_render_keep_delivery_secondary() -> TestResult {
    let mut case = prepare_failure_case()?;
    let result = render_failed_second_pass(&mut case.fixture, case.target);
    let Err(InputFailure::Run(FunctionalRunError::Host(terminal))) = result else {
        return Err("expected actual render failure".into());
    };
    verification::failure(&terminal, case.frame_number)?;
    verify_secondary_delivery(
        &mut case.fixture,
        &terminal,
        &case.group,
        &case.log,
        &case.counts,
    )
}

fn render_failed_second_pass(
    fixture: &mut Fixture,
    target: egui::Pos2,
) -> Result<(), InputFailure> {
    use super::super::{finish_frame, host_state};
    let context = fixture
        .host
        .functional_context()
        .map_err(InputFailure::Run)?;
    let owner = Rc::clone(&fixture.owner);
    let before = host_state::capture(&owner)?;
    fixture
        .host
        .prepare_input_frame(&context)
        .map_err(InputFailure::Run)?;
    let (capture, output) = draw_compound_failure(&mut fixture.host, &context, target);
    finish_frame(
        &mut fixture.host,
        capture,
        output,
        context,
        owner,
        before,
        |_| Ok(()),
    )
    .map(|_| ())
}

fn draw_compound_failure(
    host: &mut crate::host_types::StorybookHost,
    context: &egui::Context,
    target: egui::Pos2,
) -> (super::super::FrameCapture, egui::FullOutput) {
    let mut capture = super::super::FrameCapture {
        results: Vec::new(),
        pass: (0, 0, 0),
    };
    let mut input = FunctionalRunState::input();
    input.events = primary_click(target);
    let output = context.run_ui(input, |ui| {
        if ui.ctx().current_pass_index() == 0 {
            capture.run(host, ui);
            ui.ctx()
                .request_discard("exercise render failure after real callback");
        } else {
            let empty = egui::Rect::from_min_size(ui.min_rect().min, egui::Vec2::ZERO);
            ui.scope_builder(egui::UiBuilder::new().max_rect(empty), |ui| {
                capture.run(host, ui);
            });
        }
    });
    (capture, output)
}

fn prepare_failure_case() -> TestResult<FailureCase> {
    let (mut fixture, group, target) = prepare_click_target()?;
    let log = fixture.root.join("readonly-diagnostics.log");
    std::fs::write(&log, b"unchanged")?;
    let (writer, counts) = writer::CountedFile::new(std::fs::File::open(&log)?);
    fixture.host.diagnostics = WorkspaceDiagnosticConsumer::new(Box::new(writer));
    let frame_number = fixture.host.functional_context()?.cumulative_frame_nr();
    Ok(FailureCase {
        fixture,
        target,
        group,
        frame_number,
        log,
        counts,
    })
}

fn prepare_click_target() -> TestResult<(Fixture, String, egui::Pos2)> {
    let mut fixture = Fixture::new()?;
    let first = fixture.owner.try_borrow_mut()?.create_group_and_open(
        "first".into(),
        "#445566".into(),
        vec![fixture.root.join("second.md")],
    )?;
    first.binding_epoch?;
    first.outcome.dispatch.save_before_open?;
    let group = first.outcome.group_id;
    let frame = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let update = frame.accesskit.ok_or("missing accessibility update")?;
    Ok((fixture, group, header_center(&update)?))
}

fn verify_secondary_delivery(
    fixture: &mut Fixture,
    terminal: &crate::root_runtime::StorybookRootError,
    group: &str,
    log: &std::path::Path,
    counts: &std::rc::Rc<writer::Counts>,
) -> TestResult {
    let queued = GroupLifecycleAction::ToggleCollapse { id: group.into() };
    assert_eq!(
        fixture.owner.try_borrow()?.pending_group_popup_action(),
        Some(&queued)
    );
    assert!(counts.writes.get() > 0);
    let attempts = (counts.writes.get(), counts.flushes.get());
    assert_eq!(std::fs::read(log)?, b"unchanged");
    let before = fixture.capture()?;
    retry_terminal(fixture, terminal)?;
    assert_eq!(
        fixture.owner.try_borrow()?.pending_group_popup_action(),
        Some(&queued)
    );
    assert_eq!(fixture.capture()?, before);
    assert_eq!(std::fs::read(log)?, b"unchanged");
    assert_eq!((counts.writes.get(), counts.flushes.get()), attempts);
    Ok(())
}

fn retry_terminal(
    fixture: &mut Fixture,
    terminal: &crate::root_runtime::StorybookRootError,
) -> TestResult {
    let next = fixture
        .host
        .input_events(Vec::new())
        .err()
        .ok_or("retry accepted")?;
    let InputFailure::Run(FunctionalRunError::Host(next)) = next else {
        return Err("wrong retry error".into());
    };
    assert!(Arc::ptr_eq(&terminal.0, &next.0));
    Ok(())
}
