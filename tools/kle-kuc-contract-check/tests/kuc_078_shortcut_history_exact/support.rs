use super::DOCUMENT;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame, KucUiSelectionObservation,
};

pub(super) fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> Result<(EguiTextCommandSurfaceHostRootFrame, egui::FullOutput), String> {
    let mut root_frame = None;
    context.enable_accesskit();
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 600.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            root_frame = Some(
                root.show(ui)
                    .map_err(|error| format!("root show: {error:?}")),
            )
        },
    );
    full.textures_delta.clear();
    Ok((
        root_frame.ok_or_else(|| "root frame missing".to_owned())??,
        full,
    ))
}

pub(super) fn show_context_menu(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    full: &egui::FullOutput,
) -> Result<(EguiTextCommandSurfaceHostRootFrame, egui::FullOutput), String> {
    let document = node(full, DOCUMENT)?;
    frame(
        context,
        root,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::ShowContextMenu,
                target_node: document,
                target_tree: egui::accesskit::TreeId::ROOT,
                data: None,
            },
        )],
    )
}

pub(super) fn activate_pointer(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    full: &egui::FullOutput,
    label: &str,
) -> Result<
    (
        KucUiSelectionObservation,
        EguiTextCommandSurfaceHostRootFrame,
        egui::FullOutput,
    ),
    String,
> {
    let (_, bounds) = node_with_bounds(full, label)?;
    let point = egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    );
    let _ = frame(context, root, vec![egui::Event::PointerMoved(point)])?;
    let _ = frame(context, root, vec![primary_button(point, true)])?;
    let before_input = root.ui_selection_before_input().clone();
    let (root_frame, full) = frame(context, root, vec![primary_button(point, false)])?;
    Ok((before_input, root_frame, full))
}

fn primary_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn node(full: &egui::FullOutput, label: &str) -> Result<egui::accesskit::NodeId, String> {
    Ok(node_with_bounds(full, label)?.0)
}

fn node_with_bounds(
    full: &egui::FullOutput,
    label: &str,
) -> Result<(egui::accesskit::NodeId, egui::accesskit::Rect), String> {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find(|(_, node)| node.label() == Some(label) || node.value() == Some(label))
                .map(|(id, node)| (*id, node.bounds()))
        })
        .and_then(|(id, bounds)| bounds.map(|bounds| (id, bounds)))
        .ok_or_else(|| format!("AX node missing: {label}"))
}

pub(super) fn report_observation(name: &str, observation: &KucUiSelectionObservation) {
    println!(
        "{name}: phase={:?} availability={:?} snapshot={} root_frame={}",
        observation.phase(),
        observation.availability(),
        observation.snapshot().is_some(),
        observation.frame_number(),
    );
}
