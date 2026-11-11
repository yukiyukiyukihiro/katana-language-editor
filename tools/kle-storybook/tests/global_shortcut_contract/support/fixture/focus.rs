use super::super::TestResult;
use egui::accesskit::{Action, NodeId, Role, TreeId};
use kle_storybook_host::{WorkspaceEffectLog, WorkspaceEffectOutcome};

pub(super) fn target(output: &egui::FullOutput) -> TestResult<NodeId> {
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    let targets: Vec<_> = tree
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
    let [target] = targets.as_slice() else {
        return Err("expected one focus target".into());
    };
    Ok(*target)
}

pub(super) fn assert_focused(output: &egui::FullOutput, target: NodeId) -> TestResult {
    let tree = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing focus result")?;
    assert_eq!(tree.focus, target);
    Ok(())
}

pub(super) fn drain_applied(log: &WorkspaceEffectLog) -> TestResult {
    while let Some(outcome) = log.take() {
        assert!(matches!(outcome, WorkspaceEffectOutcome::Applied));
    }
    Ok(())
}

pub(super) fn focus_event(target: NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: Action::Focus,
        target_node: target,
        target_tree: TreeId::ROOT,
        data: None,
    })
}
