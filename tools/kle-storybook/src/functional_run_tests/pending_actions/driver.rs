#![cfg(test)]

use super::{Scenario, TestResult};
use crate::functional_run::FunctionalRunState;
use std::num::NonZeroUsize;

type Observation = (u64, bool, String);

pub(super) fn discarded_run(scenario: &mut Scenario) -> TestResult<Vec<Observation>> {
    let context = scenario.host.functional_context()?;
    let max_passes = NonZeroUsize::new(2).ok_or("nonzero pass budget required")?;
    context.options_mut(|options| options.max_passes = max_passes);
    let mut observations = Vec::new();
    let mut failure = None;
    let output = context.run_ui(FunctionalRunState::input(), |ui| {
        if failure.is_none() {
            failure = run_pass(scenario, ui, &mut observations).err();
        }
    });
    output.drop_without_applying_deltas();
    if let Some(error) = failure {
        return Err(error);
    }
    Ok(observations)
}

fn run_pass(
    scenario: &mut Scenario,
    ui: &mut egui::Ui,
    observations: &mut Vec<Observation>,
) -> TestResult {
    let claimed = scenario.host.show_functional_pass(ui)?;
    if observations.is_empty() {
        scenario.queue_rename()?;
        assert_eq!(scenario.name()?, "before");
        ui.ctx()
            .request_discard("check pending action consumption on the next UI pass");
    }
    observations.push((ui.ctx().cumulative_frame_nr(), claimed, scenario.name()?));
    Ok(())
}
