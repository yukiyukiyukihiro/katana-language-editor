#![cfg(test)]

use super::{Checks, InputDriver, Scenario, TestResult};
use std::path::Path;

#[path = "virtual_tabs/fixture.rs"]
mod fixture;

#[test]
fn public_root_non_demo_virtual_tabs_reorder_and_save_raw_paths() -> TestResult {
    for path in [
        "Katana://Welcome.md",
        "Katana://Guide.md",
        "Katana://ChangeLog v0.18.6",
    ] {
        verify_virtual_move(path)?;
    }
    Ok(())
}

fn verify_virtual_move(path: &str) -> TestResult {
    let mut scenario = Scenario::from_fixture(fixture::with_virtual(path)?)?;
    let before = Checks::capture(&scenario)?;
    drag_named(&mut scenario, path)?;
    before.queued(&scenario)?;
    Checks::apply(&mut scenario)?;
    before.applied_virtual(&scenario, Path::new(path))?;
    let after = Checks::capture(&scenario)?;
    InputDriver::synchronize_and_repaint(&mut scenario)?;
    Checks::no_update(&mut scenario)?;
    after.unchanged(&scenario)
}

#[test]
fn public_root_demo_tab_pointer_drag_never_starts_or_queues_a_move() -> TestResult {
    let path = "Katana://Demo/feature_walkthrough.md";
    let mut scenario = Scenario::from_fixture(fixture::with_virtual(path)?)?;
    let before = Checks::capture(&scenario)?;
    drag_named(&mut scenario, path)?;
    Checks::no_update(&mut scenario)?;
    before.unchanged(&scenario)?;
    InputDriver::synchronize_and_repaint(&mut scenario)?;
    Checks::no_update(&mut scenario)?;
    before.unchanged(&scenario)
}

fn drag_named(scenario: &mut Scenario, path: &str) -> TestResult {
    let label = Path::new(path)
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or("virtual fixture label missing")?;
    let end = InputDriver::start_named(scenario, label, None)?;
    InputDriver::primary_pointer(scenario, end, false)
}
