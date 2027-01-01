#![cfg(test)]

use super::{Checks, InputDriver, Scenario, TestResult};
use crate::workspace_owner::tests::fixture::Fixture;
use serde_json::Value;

const INVALID_ACTIVE_INDEX: usize = 91;
const EXPECTED_TAB_COUNT: usize = 3;

#[test]
fn public_root_pinned_drag_preserves_pin_sorted_order_and_persists_once() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let pin = fixture.owner.toggle_pin(0)?;
    pin.binding_epoch?;
    assert_eq!(pin.outcome.pinned, Some(true));
    assert!(!pin.outcome.persistence?.has_failed());
    let mut scenario = Scenario::from_fixture(fixture)?;
    let before = Checks::capture(&scenario)?;
    InputDriver::drag_to_end(&mut scenario)?;
    before.queued(&scenario)?;
    Checks::apply(&mut scenario)?;
    before.applied_pinned(&scenario)?;
    let after = Checks::capture(&scenario)?;
    Checks::no_update(&mut scenario)?;
    InputDriver::synchronize_and_repaint(&mut scenario)?;
    Checks::no_update(&mut scenario)?;
    after.unchanged(&scenario)
}

#[test]
fn public_root_pinned_drag_keeps_missing_active_selection_and_persists_once() -> TestResult {
    verify_drag_with_active(None, Value::Null)?;
    verify_drag_with_active(
        Some(INVALID_ACTIVE_INDEX),
        Value::from(INVALID_ACTIVE_INDEX),
    )
}

fn verify_drag_with_active(active: Option<usize>, persisted_active: Value) -> TestResult {
    let mut fixture = Fixture::new(active, false)?;
    let pin = fixture.owner.toggle_pin(0)?;
    pin.binding_epoch?;
    assert_eq!(pin.outcome.pinned, Some(true));
    assert!(!pin.outcome.persistence?.has_failed());
    let mut scenario = Scenario::from_fixture(fixture)?;
    let before = Checks::capture(&scenario)?;
    drag_inactive_tab_to_end(&mut scenario)?;
    before.queued(&scenario)?;
    Checks::apply(&mut scenario)?;
    assert_persisted_drag(&scenario, active, &persisted_active)?;
    let applied = Checks::capture(&scenario)?;
    Checks::no_update(&mut scenario)?;
    InputDriver::synchronize_and_repaint(&mut scenario)?;
    Checks::no_update(&mut scenario)?;
    applied.unchanged(&scenario)
}

fn drag_inactive_tab_to_end(scenario: &mut Scenario) -> TestResult {
    let initial = super::drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let source = super::unique_center(&initial, "a.md", egui::accesskit::Role::Button)?;
    let end = InputDriver::end_point(&initial)?;
    InputDriver::move_to(scenario, source, end, None)?;
    InputDriver::primary_pointer(scenario, end, false)
}

fn assert_persisted_drag(
    scenario: &Scenario,
    active: Option<usize>,
    persisted_active: &Value,
) -> TestResult {
    let owner = scenario.owner.borrow();
    assert_eq!(owner.view().raw_active_index, active);
    assert_pin_order(&owner.view().documents);
    assert_saved_state(scenario, &owner, persisted_active)
}

fn assert_pin_order(documents: &[crate::WorkspaceDocumentView]) {
    assert_eq!(
        documents.iter().map(|doc| doc.pinned).collect::<Vec<_>>(),
        [true, false, false]
    );
    assert_eq!(
        documents
            .iter()
            .map(|doc| doc.path.file_name())
            .collect::<Vec<_>>(),
        ["a.md", "missing.md", "b.md"].map(|name| Some(std::ffi::OsStr::new(name)))
    );
}

fn assert_saved_state(
    scenario: &Scenario,
    owner: &crate::WorkspaceAppOwner,
    persisted_active: &Value,
) -> TestResult {
    let root = scenario.path.parent().ok_or("fixture root missing")?;
    let settings: Value = serde_json::from_slice(&std::fs::read(root.join("settings.json"))?)?;
    assert_eq!(settings["workspace"]["active_tab_idx"], *persisted_active);
    assert_eq!(
        settings["workspace"]["open_tabs"].as_array().map(Vec::len),
        Some(EXPECTED_TAB_COUNT)
    );
    let session = owner.context.store.workspace_state_path(root)?;
    let saved: Value = serde_json::from_slice(&std::fs::read(session)?)?;
    assert_eq!(saved["active_path"], Value::Null);
    let tabs = saved["tabs"].as_array().ok_or("missing saved tabs")?;
    let expected = [("a.md", true), ("missing.md", false), ("b.md", false)];
    assert_eq!(tabs.len(), expected.len());
    for (tab, (name, pinned)) in tabs.iter().zip(expected) {
        assert_eq!(tab["path"], serde_json::to_value(root.join(name))?);
        assert_eq!(tab["pinned"], Value::from(pinned));
    }
    Ok(())
}
