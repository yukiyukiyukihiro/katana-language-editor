#![cfg(test)]

use super::{FunctionalRunState, StorybookWindowApp, TestResult};
use egui::accesskit::{Action, ActionRequest, NodeId, Role, TreeId, TreeUpdate};

pub(super) fn focus_and_select(
    app: &mut StorybookWindowApp,
    context: &egui::Context,
) -> TestResult {
    let output = render(app, context, FunctionalRunState::input());
    let target = editable_target(output.platform_output.accesskit_update.as_ref());
    output.drop_without_applying_deltas();
    request_text_focus(app, context, target?)?;
    let mut select = FunctionalRunState::input();
    select.events = FunctionalRunState::select_all();
    render(app, context, select).drop_without_applying_deltas();
    let _hidden = context.run_logic(&FunctionalRunState::input(), |ctx| app.advance_native(ctx));
    assert!(app.lifecycle_error.lock().map_err(|_| "slot")?.is_none());
    Ok(())
}

fn editable_target(update: Option<&TreeUpdate>) -> Result<NodeId, Box<dyn std::error::Error>> {
    let update = update.ok_or("missing AX update")?;
    let mut targets = update
        .nodes
        .iter()
        .filter(|(_, node)| {
            node.role() == Role::MultilineTextInput
                && node.supports_action(Action::Focus)
                && !node.is_disabled()
                && !node.is_hidden()
        })
        .map(|(id, _)| *id);
    let target = targets.next().ok_or("expected one editable text target")?;
    if targets.next().is_some() {
        return Err("expected one editable text target".into());
    }
    Ok(target)
}

fn request_text_focus(
    app: &mut StorybookWindowApp,
    context: &egui::Context,
    target: NodeId,
) -> TestResult {
    let mut input = FunctionalRunState::input();
    input
        .events
        .push(egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::Focus,
            target_node: target,
            target_tree: TreeId::ROOT,
            data: None,
        }));
    let output = render(app, context, input);
    let focused = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing focus update")
        .map(|update| update.focus);
    output.drop_without_applying_deltas();
    assert_eq!(focused?, target);
    Ok(())
}

pub(super) fn render(
    app: &mut StorybookWindowApp,
    context: &egui::Context,
    raw: egui::RawInput,
) -> egui::FullOutput {
    context.run_ui(raw, |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
    })
}
