use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
};

const VIEWPORT_WIDTH: f32 = 960.0;
const VIEWPORT_HEIGHT: f32 = 720.0;

pub(super) fn interact(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    require_selection: bool,
) -> Result<EguiTextCommandSurfaceHostRootFrame, String> {
    let mut frame = render(context, root, egui::RawInput::default())?;
    let locator = frame.interaction_locator();
    let mut continuation = if require_selection {
        locator.begin_text_selection()
    } else {
        locator.begin_text_focus()
    }
    .map_err(|error| format!("pointer locator: {error:?}"))?;
    loop {
        let mut input = egui::RawInput::default();
        continuation
            .apply_to_raw_input_once(&mut input)
            .map_err(|error| format!("pointer input: {error:?}"))?;
        frame = render(context, root, input)?;
        let Some(next) = continuation
            .advance(frame.interaction_locator())
            .map_err(|error| format!("pointer advance: {error:?}"))?
        else {
            return Ok(frame);
        };
        continuation = next;
    }
}

fn render(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    mut input: egui::RawInput,
) -> Result<EguiTextCommandSurfaceHostRootFrame, String> {
    input.screen_rect = Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    ));
    let mut results = Vec::new();
    let mut output = context.run_ui(input, |ui| {
        results.push(root.show(ui).map_err(|error| error.to_string()));
    });
    output.textures_delta.clear();
    crate::test_support_frame_results::finish(results, output.platform_output.num_completed_passes)
        .map_err(|error| error.to_string())
}
