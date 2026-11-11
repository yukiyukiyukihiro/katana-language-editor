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
    let mut result = None;
    let mut output = context.run_ui(input, |context| {
        egui::CentralPanel::default().show(context, |ui| result = Some(host.show_interactive(ui)));
    });
    output.textures_delta.clear();
    Ok(result.ok_or("root frame")??)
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
