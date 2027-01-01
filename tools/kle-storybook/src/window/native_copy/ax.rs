use super::{TestResult, fixture::Fixture};
use egui::accesskit::{Action, ActionRequest, NodeId, Role, TreeId};

pub(super) struct FocusObservation {
    targets: Vec<NodeId>,
    focused: NodeId,
}

impl FocusObservation {
    pub(super) fn capture(output: &egui::FullOutput) -> TestResult<Self> {
        let update = output
            .platform_output
            .accesskit_update
            .as_ref()
            .ok_or("missing AX update")?;
        assert_eq!(update.tree_id, TreeId::ROOT);
        let targets = update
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
        Ok(Self {
            targets,
            focused: update.focus,
        })
    }

    pub(super) fn target(&self) -> TestResult<NodeId> {
        match self.targets.as_slice() {
            [target] => Ok(*target),
            [] => Err("missing current visible enabled multiline AX target".into()),
            _ => Err("ambiguous current multiline AX targets".into()),
        }
    }

    pub(super) fn assert_focused(&self, target: NodeId) -> TestResult {
        assert_eq!(self.target()?, target);
        assert_eq!(self.focused, target);
        Ok(())
    }

    pub(super) fn focused_node(&self) -> NodeId {
        self.focused
    }
}

impl Fixture {
    pub(super) fn focus(&mut self) -> TestResult<super::frame::FrameObservation> {
        let initial = self.frame(Vec::new())?;
        let target = initial.focus.target()?;
        let focus = egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::Focus,
            target_node: target,
            target_tree: TreeId::ROOT,
            data: None,
        });
        let frame = self.frame(vec![focus])?;
        frame.focus.assert_focused(target)?;
        self.focused_target = Some(target);
        Ok(frame)
    }
}
