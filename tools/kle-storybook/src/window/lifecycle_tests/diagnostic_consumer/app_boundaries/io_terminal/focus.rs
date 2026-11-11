use super::{AppCase, FrameEvidence, TestResult, input};
use egui::{
    Event, Key, Modifiers,
    accesskit::{Action, ActionRequest, NodeId, Role, TreeId},
};

#[derive(Default)]
struct Observation {
    targets: Vec<NodeId>,
    focused: Option<NodeId>,
}

impl Observation {
    fn from_output(output: &egui::FullOutput) -> Self {
        let mut observation = Self::default();
        let Some(update) = output.platform_output.accesskit_update.as_ref() else {
            return observation;
        };
        if update.tree_id != TreeId::ROOT {
            return observation;
        }
        observation.focused = Some(update.focus);
        observation.targets = update
            .nodes
            .iter()
            .filter(|(_, node)| {
                node.role() == Role::MultilineTextInput
                    && node.supports_action(Action::Focus)
                    && !node.is_disabled()
                    && !node.is_hidden()
            })
            .map(|(id, _)| *id)
            .collect();
        observation
    }

    fn unique_target(&self) -> TestResult<NodeId> {
        match self.targets.as_slice() {
            [target] => Ok(*target),
            [] => Err("no current visible enabled AX multiline Focus target".into()),
            _ => Err("ambiguous current AX multiline Focus targets".into()),
        }
    }

    fn focused_target(&self, target: NodeId) -> bool {
        matches!(self.targets.as_slice(), [current] if *current == target)
            && self.focused == Some(target)
    }
}

pub(super) fn prepare(case: &mut AppCase) -> TestResult {
    case.focus_text()?;
    let observation = observed_frame(case, input())?;
    let target = observation.unique_target()?;
    if !observation.focused_target(target) {
        let focused = observed_frame(case, focus_input(target))?;
        assert!(focused.focused_target(target));
    }
    case.successful(caret_end_input())?;
    assert!(observed_frame(case, input())?.focused_target(target));
    Ok(())
}

fn observed_frame(case: &mut AppCase, raw: egui::RawInput) -> TestResult<Observation> {
    let mut result = None;
    let output = case.context.run_ui(raw, |ui| {
        result = Some(
            case.host
                .begin_workspace_update(ui.ctx())
                .and_then(|()| case.host.show_interactive(ui)),
        );
    });
    let observation = Observation::from_output(&output);
    let _evidence = FrameEvidence::take(output)?;
    let receipt = result.ok_or("focus observation did not show real root")??;
    assert!(receipt.consumed_once());
    assert_eq!(receipt.root_identity(), case.expected_root_identity());
    Ok(observation)
}

fn focus_input(target: NodeId) -> egui::RawInput {
    let mut raw = input();
    raw.events
        .push(Event::AccessKitActionRequest(ActionRequest {
            action: Action::Focus,
            target_node: target,
            target_tree: TreeId::ROOT,
            data: None,
        }));
    raw
}

fn caret_end_input() -> egui::RawInput {
    let mut raw = input();
    for pressed in [true, false] {
        raw.events.push(Event::Key {
            key: Key::End,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::default(),
        });
    }
    raw
}
