use super::{Fixture, FunctionalRunState, LEFT, ObservedFrame, RIGHT, SOURCE, TestResult};
use egui::accesskit::{Rect, Role, TreeUpdate};

const TAB_COUNT: usize = 4;

pub(super) fn drag_to_ungrouped_slot(fixture: &mut Fixture) -> TestResult<ObservedFrame<()>> {
    let initial = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let tree = initial
        .accesskit
        .as_ref()
        .ok_or("input frame has no AX tree")?;
    let source = center(tree, SOURCE)?;
    let left = bounds(tree, LEFT)?;
    let right = bounds(tree, RIGHT)?;
    let target = egui::pos2(
        ((left.x1 + right.x0) / 2.0) as f32,
        ((left.y0 + left.y1) / 2.0) as f32,
    );
    assert!(source.x < target.x);
    fixture.host.input_frame(pointer_move(source), |_| Ok(()))?;
    fixture
        .host
        .input_frame(pointer(source, true), |_| Ok(()))?;
    fixture.host.input_frame(pointer_move(target), |_| Ok(()))?;
    Ok(fixture
        .host
        .input_observed_frame(pointer(target, false), |_| Ok(()))?)
}

pub(super) fn assert_order(frame: &ObservedFrame<()>, expected: [&str; TAB_COUNT]) -> TestResult {
    let tree = frame.accesskit.as_ref().ok_or("missing input AX tree")?;
    let mut actual = expected
        .iter()
        .map(|label| bounds(tree, label).map(|rect| (rect.x0, *label)))
        .collect::<TestResult<Vec<_>>>()?;
    actual.sort_by(|left, right| left.0.total_cmp(&right.0));
    assert_eq!(
        actual
            .into_iter()
            .map(|(_, label)| label)
            .collect::<Vec<_>>(),
        expected
    );
    Ok(())
}

fn pointer_move(pos: egui::Pos2) -> egui::RawInput {
    let mut input = FunctionalRunState::input();
    input.events = vec![egui::Event::PointerMoved(pos)];
    input
}

fn pointer(pos: egui::Pos2, pressed: bool) -> egui::RawInput {
    let mut input = pointer_move(pos);
    input.events.push(egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    });
    input
}

fn center(tree: &TreeUpdate, label: &str) -> TestResult<egui::Pos2> {
    let rect = bounds(tree, label)?;
    Ok(egui::pos2(
        ((rect.x0 + rect.x1) / 2.0) as f32,
        ((rect.y0 + rect.y1) / 2.0) as f32,
    ))
}

fn bounds(tree: &TreeUpdate, label: &str) -> TestResult<Rect> {
    let nodes = tree
        .nodes
        .iter()
        .filter(|(_, node)| {
            matches!(node.role(), Role::Button | Role::Label) && node.label() == Some(label)
        })
        .filter_map(|(_, node)| node.bounds())
        .collect::<Vec<_>>();
    let [bounds] = nodes.as_slice() else {
        return Err(format!("expected exactly one AX tab bound for {label}").into());
    };
    Ok(*bounds)
}
