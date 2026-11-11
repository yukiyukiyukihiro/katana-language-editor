use super::TestResult;
use egui::{Event, Pos2, RawInput, Rect, Vec2};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
};

pub struct PassResults<T, E> {
    results: Vec<Result<T, E>>,
}
impl<T, E> Default for PassResults<T, E> {
    fn default() -> Self {
        Self {
            results: Vec::new(),
        }
    }
}
impl<T, E: std::fmt::Debug> PassResults<T, E> {
    pub fn record(&mut self, result: Result<T, E>) {
        self.results.push(result);
    }
    pub fn finish(self, completed: usize) -> Result<T, Box<dyn std::error::Error>> {
        if self.results.len() != completed
            || completed == 0
            || self.results.iter().any(Result::is_err)
        {
            return Err(format!(
                "root passes recorded={}, completed={completed}",
                self.results.len()
            )
            .into());
        }
        self.results
            .into_iter()
            .last()
            .ok_or("missing completed pass")?
            .map_err(|error| format!("{error:?}").into())
    }
}

pub struct RenderDriver;

impl RenderDriver {
    pub fn render(
        context: &egui::Context,
        root: &mut EguiTextCommandSurfaceHostRoot,
        events: Vec<Event>,
    ) -> TestResult<(EguiTextCommandSurfaceHostRootFrame, egui::FullOutput)> {
        let mut frame = PassResults::default();
        let mut output = context.run_ui(input(events), |ui| {
            egui::CentralPanel::default().show(ui, |ui| frame.record(root.show(ui)));
        });
        output.textures_delta.clear();
        let frame = frame.finish(output.platform_output.num_completed_passes)?;
        Ok((frame, output))
    }
}

fn input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 480.0))),
        events,
        ..Default::default()
    }
}
