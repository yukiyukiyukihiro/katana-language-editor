use super::{KucRootBindingReceipt, StorybookHost, TestResult};

pub(super) fn render(
    context: &egui::Context,
    host: &mut StorybookHost,
    events: Vec<egui::Event>,
) -> TestResult<KucRootBindingReceipt> {
    let input = egui::RawInput {
        events,
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(960.0, 720.0),
        )),
        ..egui::RawInput::default()
    };
    Ok(host.run_captured(context, input, true, None)?.0.receipt)
}

pub(super) fn key(key: egui::Key) -> Vec<egui::Event> {
    [true, false]
        .into_iter()
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .collect()
}
