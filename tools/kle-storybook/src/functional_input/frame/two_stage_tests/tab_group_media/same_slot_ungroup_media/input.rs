#![cfg(test)]

use super::{Fixture, GROUP, TestResult};
use crate::{functional_input::ObservedFrame, functional_run::FunctionalRunState};
use egui::accesskit::{Rect, Role, TreeUpdate};

const LEFT_BOUNDARY_INSET: f32 = 4.0;
const SOURCE: &str = "document.md";
const NEIGHBOR: &str = "second.md";

pub(super) fn drag_to_leading_boundary(fixture: &mut Fixture) -> TestResult<ObservedFrame<()>> {
    let frame = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let bounds = label_bounds(tree(&frame)?, SOURCE)?;
    let source = egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    );
    let target = egui::pos2(bounds.x0 as f32 - LEFT_BOUNDARY_INSET, source.y);
    drag(fixture, source, target)
}

pub(super) fn drag_to_same_group_boundary(fixture: &mut Fixture) -> TestResult<ObservedFrame<()>> {
    let frame = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let tree = tree(&frame)?;
    let source_bounds = label_bounds(tree, SOURCE)?;
    let neighbor_bounds = label_bounds(tree, NEIGHBOR)?;
    assert!(source_bounds.x1 <= neighbor_bounds.x0);
    assert!(source_bounds.y0 < neighbor_bounds.y1 && neighbor_bounds.y0 < source_bounds.y1);
    let source = egui::pos2(
        ((source_bounds.x0 + source_bounds.x1) / 2.0) as f32,
        ((source_bounds.y0 + source_bounds.y1) / 2.0) as f32,
    );
    let target = egui::pos2(
        ((source_bounds.x1 + neighbor_bounds.x0) / 2.0) as f32,
        source.y,
    );
    assert!(target.x > source_bounds.x0 as f32 && target.x < neighbor_bounds.x1 as f32);
    assert!(target.y >= source_bounds.y0 as f32 && target.y <= source_bounds.y1 as f32);
    drag(fixture, source, target)
}

fn drag(
    fixture: &mut Fixture,
    source: egui::Pos2,
    target: egui::Pos2,
) -> TestResult<ObservedFrame<()>> {
    fixture
        .host
        .input_events(vec![egui::Event::PointerMoved(source)])?;
    fixture
        .host
        .input_frame(super::super::pointer_input(source, true), |_| Ok(()))?;
    fixture
        .host
        .input_events(vec![egui::Event::PointerMoved(target)])?;
    Ok(fixture
        .host
        .input_observed_frame(super::super::pointer_input(target, false), |_| Ok(()))?)
}

pub(super) fn assert_tabs(frame: &ObservedFrame<()>, grouped: bool) -> TestResult {
    let tree = tree(frame)?;
    let headers = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::Button && node.label() == Some(GROUP));
    assert_eq!(headers.count(), usize::from(grouped));
    assert!(label_bounds(tree, SOURCE)?.x0 < label_bounds(tree, NEIGHBOR)?.x0);
    Ok(())
}

pub(super) fn assert_same_group_boundary(frame: &ObservedFrame<()>) -> TestResult {
    let tree = tree(frame)?;
    let source = label_bounds(tree, SOURCE)?;
    let neighbor = label_bounds(tree, NEIGHBOR)?;
    assert!(source.x1 <= neighbor.x0);
    assert!(source.y0 < neighbor.y1 && neighbor.y0 < source.y1);
    Ok(())
}

fn tree(frame: &ObservedFrame<()>) -> TestResult<&TreeUpdate> {
    frame
        .accesskit
        .as_ref()
        .ok_or_else(|| "missing AX tree".into())
}

fn label_bounds(tree: &TreeUpdate, label: &str) -> TestResult<Rect> {
    let mut bounds = tree.nodes.iter().filter_map(|(_, node)| {
        (matches!(node.role(), Role::Label | Role::Button) && node.label() == Some(label))
            .then(|| node.bounds())
            .flatten()
    });
    let result = bounds.next().ok_or("missing AX tab label bounds")?;
    assert!(
        bounds.next().is_none(),
        "duplicate AX label bounds for {label}"
    );
    assert!(
        [result.x0, result.x1, result.y0, result.y1]
            .iter()
            .all(|coordinate| coordinate.is_finite())
    );
    assert!(result.x0 < result.x1 && result.y0 < result.y1);
    Ok(result)
}
