use super::super::support::{self, Forwarder};
use super::Source;
use crate::{KucRootBinding, UnforwardedKucFrame};

pub(super) fn focus_text_input(
    context: &egui::Context,
    root: &mut KucRootBinding,
) -> Result<(), String> {
    let (frames, output) = support::draw_output(context, root, Vec::new())?;
    drop(frames);
    let point = text_input_center(&output)?;
    output.drop_without_applying_deltas();
    drop(support::draw(context, root, click_events(point))?);
    Ok(())
}

fn text_input_center(output: &egui::FullOutput) -> Result<egui::Pos2, String> {
    let bounds = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("accessibility")?
        .nodes
        .iter()
        .find_map(|(_, node)| {
            matches!(
                node.role(),
                egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
            )
            .then(|| node.bounds())
            .flatten()
        })
        .ok_or("text bounds")?;
    Ok(egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    ))
}

fn click_events(point: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(point),
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

pub(super) fn draw_text_input_inside_context(
    context: &egui::Context,
    root: &mut KucRootBinding,
    source: &Source,
) -> Result<Vec<UnforwardedKucFrame>, String> {
    let (frames, output) = support::run(context, vec![egui::Event::Text("x".to_owned())], |ui| {
        let frame = root
            .show_current_unforwarded(ui)
            .map_err(|e| format!("frame: {e:?}"))?;
        assert_eq!(source.0, "editable");
        Ok(frame)
    })?;
    output.drop_without_applying_deltas();
    Ok(frames)
}

pub(super) fn forward_text_input(
    root: &mut KucRootBinding,
    mut frames: Vec<UnforwardedKucFrame>,
    source: &mut Source,
) -> Result<(), String> {
    let mut forwarder = Forwarder::default();
    root.forward_unforwarded(frames.pop().ok_or("frame")?, &mut forwarder)
        .map_err(|e| format!("forward: {e:?}"))?;
    forwarder
        .0
        .take()
        .ok_or("transport")?
        .dispatch_once(source)
        .map_err(|e| format!("dispatch: {e:?}"))?;
    assert_ne!(source.0, "editable");
    assert!(source.0.contains('x'));
    Ok(())
}
