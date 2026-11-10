#![cfg(test)]

use super::{Checks, InputDriver, Scenario, TestResult, drive};
use crate::WorkspaceTabOutcome;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

pub(super) struct Pulse {
    armed: Arc<AtomicBool>,
    requests: Arc<AtomicUsize>,
}

impl Pulse {
    fn install(context: &egui::Context) -> TestResult<Self> {
        let armed = Arc::new(AtomicBool::new(false));
        let requests = Arc::new(AtomicUsize::new(0));
        let flag = Arc::clone(&armed);
        let count = Arc::clone(&requests);
        let max_passes = std::num::NonZeroUsize::new(2).ok_or("invalid pass limit")?;
        context.options_mut(|options| options.max_passes = max_passes);
        context.on_end_pass(
            "root drag discard",
            Arc::new(move |ui| {
                if flag.swap(false, Ordering::SeqCst) {
                    count.fetch_add(1, Ordering::SeqCst);
                    ui.ctx().request_discard("root drag test");
                }
            }),
        );
        Ok(Self { armed, requests })
    }

    pub(super) fn arm(&self) {
        self.armed.store(true, Ordering::SeqCst);
    }

    pub(super) fn verify(&self, output: &egui::FullOutput) -> TestResult {
        let requests = self.requests.load(Ordering::SeqCst);
        let completed = output.platform_output.num_completed_passes;
        if requests != 1 || completed != 2 {
            return Err(
                format!("discard requests={requests}, completed passes={completed}").into(),
            );
        }
        Ok(())
    }
}

#[test]
fn escape_cancels_without_update() -> TestResult {
    cancel(None)
}

#[test]
fn discard_on_start_preserves_cancel() -> TestResult {
    cancel(Some("start"))
}

#[test]
fn discard_on_escape_preserves_cancel() -> TestResult {
    cancel(Some("escape"))
}

#[test]
fn discard_on_cancelled_release_preserves_cancel() -> TestResult {
    cancel(Some("release"))
}

fn cancel(step: Option<&str>) -> TestResult {
    let mut scenario = Scenario::new()?;
    let before = Checks::capture(&scenario)?;
    let pulse = Pulse::install(&scenario.context)?;
    let end = InputDriver::start(&mut scenario, (step == Some("start")).then_some(&pulse))?;
    escape(&mut scenario, &pulse, step)?;
    release(&mut scenario, &pulse, step, end)?;
    let outcomes = scenario.log.drain();
    assert!(
        matches!(
            outcomes.as_slice(),
            [
                WorkspaceTabOutcome::DragStarted,
                WorkspaceTabOutcome::DragCancelled
            ]
        ),
        "step={step:?}, outcomes={outcomes:?}"
    );
    before.unchanged(&scenario)?;
    Checks::no_update(&mut scenario)?;
    InputDriver::synchronize_and_repaint(&mut scenario)?;
    Checks::no_update(&mut scenario)?;
    before.unchanged(&scenario)
}

fn escape(scenario: &mut Scenario, pulse: &Pulse, step: Option<&str>) -> TestResult {
    if step == Some("escape") {
        pulse.arm();
    }
    let output = drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    )?;
    if step == Some("escape") {
        pulse.verify(&output)?;
    }
    Ok(())
}

fn release(
    scenario: &mut Scenario,
    pulse: &Pulse,
    step: Option<&str>,
    end: egui::Pos2,
) -> TestResult {
    if step == Some("release") {
        pulse.arm();
    }
    let output = drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    )?;
    if step == Some("release") {
        pulse.verify(&output)?;
    }
    Ok(())
}

#[test]
fn discard_on_end_release_applies_once() -> TestResult {
    let mut scenario = Scenario::new()?;
    let before = Checks::capture(&scenario)?;
    let pulse = Pulse::install(&scenario.context)?;
    let end = InputDriver::start(&mut scenario, None)?;
    pulse.arm();
    let output = drive(
        &scenario.context,
        &mut scenario.root,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    )?;
    pulse.verify(&output)?;
    before.queued(&scenario)?;
    Checks::apply(&mut scenario)?;
    before.applied(&scenario)?;
    let applied = Checks::capture(&scenario)?;
    Checks::no_update(&mut scenario)?;
    InputDriver::synchronize_and_repaint(&mut scenario)?;
    Checks::no_update(&mut scenario)?;
    applied.unchanged(&scenario)
}
