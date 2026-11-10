#![cfg(test)]

#[path = "phase_input/actions.rs"]
mod actions;
#[path = "phase_input/applied.rs"]
mod applied;
#[path = "phase_input/files.rs"]
mod files;
#[path = "phase_input/queued.rs"]
mod queued;
#[path = "phase_input/setup.rs"]
mod setup;

use super::{Scenario, TestResult};

#[test]
fn normal_root_arbitrates_accesskit_navigation_and_unpin_in_one_frame() -> TestResult {
    for navigation_first in [true, false] {
        let mut scenario = Scenario::new()?;
        let disk = setup::prepare(&mut scenario)?;
        let tree = setup::synchronize(&mut scenario)?;
        queued::submit_pair(&mut scenario, &tree, navigation_first, &disk)?;
        applied::advance_once(&mut scenario, &disk)?;
    }
    Ok(())
}
