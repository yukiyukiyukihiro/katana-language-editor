use super::{EguiTextCommandSurfaceHostRootFrame, RootSession, TestResult};
use egui::{
    Event, FullOutput, Key, Modifiers,
    accesskit::{Action, ActionRequest, NodeId, Role, TreeId},
};
use katana_ui_core::egui::OpaqueRootArtifactReceiptWriter;

#[derive(Default)]
pub(super) struct Observation {
    targets: Vec<NodeId>,
    focused: Option<NodeId>,
}

impl Observation {
    pub(super) fn from_output(output: &FullOutput) -> Self {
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
            [] => Err("no enabled visible AX multiline Focus target in ROOT tree".into()),
            _ => Err("ambiguous enabled visible AX multiline Focus targets in ROOT tree".into()),
        }
    }

    fn focused_target(&self, target: NodeId) -> bool {
        matches!(self.targets.as_slice(), [current] if *current == target)
            && self.focused == Some(target)
    }
}

impl RootSession {
    pub fn focus(&mut self) -> TestResult {
        self.queue(Vec::new())?;
        self.delivery.consume()?;
        let target = self.focus_observation.unique_target()?;
        if self.focus_observation.focused_target(target) {
            return self.caret_end();
        }
        let frame = self.queue(vec![Event::AccessKitActionRequest(ActionRequest {
            action: Action::Focus,
            target_node: target,
            target_tree: TreeId::ROOT,
            data: None,
        })])?;
        self.delivery.consume()?;
        if self.focus_observation.focused_target(target) {
            return self.caret_end();
        }
        focus_failure(&frame, target)
    }

    fn caret_end(&mut self) -> TestResult {
        self.send(vec![key_event(Key::End, true), key_event(Key::End, false)])?;
        Ok(())
    }
}

fn key_event(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::default(),
    }
}

fn focus_failure(frame: &EguiTextCommandSurfaceHostRootFrame, target: NodeId) -> TestResult {
    let directory = tempfile::tempdir()?.keep();
    let artifact = OpaqueRootArtifactReceiptWriter::new().write(
        frame,
        &directory,
        "text-focus-unavailable",
    )?;
    Err(
        format!(
            "AX Focus preparation failed: the same current enabled visible multiline target must be focused; target={target:?}; artifact={artifact:?}"
        )
        .into(),
    )
}
