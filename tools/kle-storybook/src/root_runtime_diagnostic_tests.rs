use super::interactive_input;
use crate::host_types::StorybookProjectionProvider;
use crate::root_runtime::{InjectedProjection, StorybookProjection};
use katana_language_editor_egui::KucRootBindingReceipt;
use katana_ui_core::egui::diagnostics_list::DiagnosticsTargetIdentity;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, FullTextCommandSurfaceScenarioId,
    KucInteractionActionClass, KucInteractionLocatorError,
};

type Frame = (
    EguiTextCommandSurfaceHostRootFrame,
    KucRootBindingReceipt,
    egui::accesskit::TreeUpdate,
);

fn render(
    context: &egui::Context,
    projection: &mut impl StorybookProjection,
    input: egui::RawInput,
) -> Result<Frame, Box<dyn std::error::Error>> {
    let mut pending = None;
    let mut output = context.run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            pending = Some(projection.show_current_unforwarded(ui));
        });
    });
    let update = output.platform_output.accesskit_update.take();
    output.drop_without_applying_deltas();
    let finished = projection.forward_unforwarded(pending.ok_or("missing frame")??)?;
    let (frame, receipt) = (finished.closed, finished.receipt);
    assert!(receipt.consumed_once());
    Ok((frame, receipt, update.ok_or("missing AccessKit update")?))
}

fn warning_is_actionable(
    frame: &EguiTextCommandSurfaceHostRootFrame,
) -> Result<bool, KucInteractionLocatorError> {
    match frame.interaction_locator().request_accesskit_activation(
        &DiagnosticsTargetIdentity::item("workspace-warning"),
        KucInteractionActionClass::DiagnosticsItem,
    ) {
        Ok(_) => Ok(true),
        Err(KucInteractionLocatorError::Missing) => Ok(false),
        Err(error) => Err(error),
    }
}

fn select_scope(
    frame: &EguiTextCommandSurfaceHostRootFrame,
    scope: &str,
) -> Result<egui::RawInput, String> {
    let identity = DiagnosticsTargetIdentity::scope(scope);
    let mut activation = frame
        .interaction_locator()
        .request_accesskit_activation(&identity, KucInteractionActionClass::DiagnosticsScope)
        .map_err(|error| format!("locate scope: {error:?}"))?;
    let mut input = interactive_input();
    activation
        .apply_to_raw_input_once(&mut input)
        .map_err(|error| format!("activate scope: {error:?}"))?;
    Ok(input)
}

fn scope_node(
    update: &egui::accesskit::TreeUpdate,
    label: &str,
) -> Result<egui::accesskit::NodeId, String> {
    let mut matching = update.nodes.iter().filter(|(_, node)| {
        node.role() == egui::accesskit::Role::RadioButton && node.label() == Some(label)
    });
    let Some((id, _)) = matching.next() else {
        return Err(format!("missing scope node: {label}"));
    };
    if matching.next().is_some() {
        return Err(format!("duplicate scope node: {label}"));
    }
    Ok(*id)
}

#[test]
fn published_scenario_scope_switch_focuses_each_requested_scope() -> super::TestResult {
    let context = egui::Context::default();
    context.enable_accesskit();
    let (provider, _) =
        StorybookProjectionProvider::for_scenario(FullTextCommandSurfaceScenarioId::WorkspaceTabs)?;
    let mut projection = InjectedProjection::new(provider)?;
    let (mut frame, initial, tree) = render(&context, &mut projection, interactive_input())?;
    let scopes = [
        ("current", scope_node(&tree, "現在の診断範囲")?),
        ("all", scope_node(&tree, "全件の診断 ⭐️")?),
    ];
    assert!(warning_is_actionable(&frame)?);
    for (scope, expected_focus) in scopes {
        let (next, receipt, tree) =
            render(&context, &mut projection, select_scope(&frame, scope)?)?;
        assert_eq!(tree.focus, expected_focus);
        assert!(warning_is_actionable(&next)?);
        assert_eq!(receipt.event_cardinality(), 1);
        assert_eq!(initial.root_identity(), receipt.root_identity());
        frame = next;
    }
    Ok(())
}
