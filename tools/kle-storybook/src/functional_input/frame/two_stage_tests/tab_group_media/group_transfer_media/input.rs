use super::super::effect::FrameStamp;
use super::super::{Fixture, TestResult, assert_media, tab_receipts};
use crate::functional_run::FunctionalRunState;
use egui::accesskit::{Role, TreeUpdate};
use std::path::Path;

const SOURCE_LABEL: &str = "second.md";
const LEFT_LABEL: &str = "document.md";
const RIGHT_LABEL: &str = "third.md";
const ORIGIN_HEADER: &str = "Drag source";
const DESTINATION_HEADER: &str = "Drop target";

pub(super) fn capture(
    fixture: &mut Fixture,
    output: &Path,
    before: usize,
) -> TestResult<FrameStamp> {
    let (source, target) = positions(fixture)?;
    fixture.host.input_frame(pointer_move(source), |_| Ok(()))?;
    fixture
        .host
        .input_frame(pointer(source, true), |_| Ok(()))?;
    fixture.host.input_frame(pointer_move(target), |_| Ok(()))?;
    let frame = fixture
        .host
        .input_observed_frame(pointer(target, false), |_| Ok(()))?;
    assert_eq!(tab_receipts(&fixture.host), before + 2);
    assert_transfer_input(&frame)?;
    let stamp = FrameStamp::capture(&frame)?;
    let receipt = frame.write_artifact(&fixture.host, output, super::INPUT)?;
    assert_eq!(receipt.stage_id(), super::INPUT);
    assert_media(output, super::INPUT)?;
    Ok(stamp)
}

fn assert_transfer_input(frame: &crate::functional_input::ObservedFrame<()>) -> TestResult {
    let tree = frame
        .accesskit
        .as_ref()
        .ok_or("input frame has no AX tree")?;
    assert_eq!(header_count(tree, ORIGIN_HEADER), 1);
    assert_eq!(header_count(tree, DESTINATION_HEADER), 1);
    bounds(tree, SOURCE_LABEL)?;
    Ok(())
}

pub(super) fn assert_transfer_applied(
    frame: &crate::functional_input::ObservedFrame<()>,
) -> TestResult {
    let tree = frame
        .accesskit
        .as_ref()
        .ok_or("transfer frame has no AX tree")?;
    assert_eq!(header_count(tree, ORIGIN_HEADER), 0);
    assert_eq!(header_count(tree, DESTINATION_HEADER), 1);
    bounds(tree, SOURCE_LABEL)?;
    Ok(())
}

fn header_count(tree: &TreeUpdate, name: &str) -> usize {
    tree.nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::Button && node.label() == Some(name))
        .count()
}

fn positions(fixture: &mut Fixture) -> TestResult<(egui::Pos2, egui::Pos2)> {
    let observed = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let tree = observed.accesskit.as_ref().ok_or("missing AX tree")?;
    let source = center(tree, SOURCE_LABEL)?;
    let left = bounds(tree, LEFT_LABEL)?;
    let right = bounds(tree, RIGHT_LABEL)?;
    let target = egui::pos2(
        ((left.x1 + right.x0) / 2.0) as f32,
        ((left.y0 + left.y1) / 2.0) as f32,
    );
    assert!(target.x.is_finite() && target.y.is_finite());

    Ok((source, target))
}

fn pointer(pos: egui::Pos2, pressed: bool) -> egui::RawInput {
    let mut input = FunctionalRunState::input();
    input.events = vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ];
    input
}

fn pointer_move(pos: egui::Pos2) -> egui::RawInput {
    let mut input = FunctionalRunState::input();
    input.events = vec![egui::Event::PointerMoved(pos)];
    input
}

fn center(tree: &TreeUpdate, label: &str) -> TestResult<egui::Pos2> {
    let bounds = bounds(tree, label)?;
    Ok(egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    ))
}

fn bounds(tree: &TreeUpdate, label: &str) -> TestResult<egui::accesskit::Rect> {
    let nodes = tree
        .nodes
        .iter()
        .filter(|(_, node)| {
            matches!(node.role(), Role::Button | Role::Label) && node.label() == Some(label)
        })
        .collect::<Vec<_>>();
    let [(_, node)] = nodes.as_slice() else {
        return Err(format!("expected one AX tab labeled {label}").into());
    };
    node.bounds()
        .ok_or_else(|| format!("missing bounds for {label}").into())
}
