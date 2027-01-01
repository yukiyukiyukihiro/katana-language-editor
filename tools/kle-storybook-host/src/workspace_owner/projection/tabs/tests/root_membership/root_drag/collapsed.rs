#![cfg(test)]

use super::{CENTER_DIVISOR, Checks, END_INPUT_MARGIN, InputDriver, Scenario, TestResult};
use super::{drive, unique_center};
use crate::workspace_owner::tests::fixture::Fixture;

const SOURCE_SLOT: usize = 2;

#[test]
fn public_root_collapsed_group_drag_uses_visible_boundary_without_hidden_member() -> TestResult {
    let mut fixture = Fixture::new(Some(SOURCE_SLOT), false)?;
    let collapse = fixture
        .owner
        .apply_group_lifecycle(crate::GroupLifecycleAction::ToggleCollapse { id: "g".into() })?;
    collapse.binding_epoch?;
    assert!(!collapse.outcome?.has_failed());
    let mut scenario = Scenario::from_fixture(fixture)?;
    let before = Checks::capture(&scenario)?;
    InputDriver::drag_before_first(&mut scenario)?;
    before.queued(&scenario)?;
    Checks::apply(&mut scenario)?;
    before.applied_collapsed(&scenario)?;
    let after = Checks::capture(&scenario)?;
    InputDriver::synchronize_and_repaint(&mut scenario)?;
    Checks::no_update(&mut scenario)?;
    after.unchanged(&scenario)
}

impl InputDriver {
    fn drag_before_first(scenario: &mut Scenario) -> TestResult {
        let initial = drive(&scenario.context, &mut scenario.root, Vec::new())?;
        let tree = Self::tree(&initial)?;
        assert!(!tree.nodes.iter().any(|(_, node)| is_hidden_member(node)));
        let source = unique_center(&initial, "b.md", egui::accesskit::Role::Label)?;
        let bounds = Self::label_bounds(tree, "missing.md")?;
        Self::finite_bounds(bounds)?;
        let destination = egui::Pos2::new(
            bounds.x0 as f32 - END_INPUT_MARGIN,
            ((bounds.y0 + bounds.y1) / CENTER_DIVISOR) as f32,
        );
        Self::move_to(scenario, source, destination, None)?;
        Self::primary_pointer(scenario, destination, false)
    }
}

fn is_hidden_member(node: &egui::accesskit::Node) -> bool {
    matches!(
        node.role(),
        egui::accesskit::Role::Button | egui::accesskit::Role::Label
    ) && node.label() == Some("a.md")
}
