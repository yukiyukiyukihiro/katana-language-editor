use crate::host_types::{STORYBOOK_VIEWPORT_HEIGHT, STORYBOOK_VIEWPORT_WIDTH, StorybookHost};
use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
mod coordinator;
mod exit;
mod native;
#[cfg(feature = "native-acceptance")]
mod native_evidence;
#[cfg(test)]
use exit::take_lifecycle_error;
pub(crate) use exit::{WindowExitError, WindowLifecycleFailure};
use exit::{finish_native, has_failure, record_first};
#[cfg(feature = "native-acceptance")]
pub(crate) use native_evidence::EXPECTED_COMMIT as EXPECTED_NATIVE_IME_COMMIT;

pub struct StorybookWindow {
    frames: usize,
    workspace: PathBuf,
}

impl StorybookWindow {
    pub fn new(frames: usize) -> Self {
        Self {
            frames,
            workspace: PathBuf::from("target/kle-storybook-workspace"),
        }
    }

    pub(crate) fn with_workspace(mut self, path: &Path) -> Self {
        self.workspace = path.to_owned();
        self
    }

    pub(crate) fn run(self, frame_limit: Option<usize>) -> Result<(), WindowExitError> {
        let lifecycle_error = Arc::new(Mutex::new(None));
        let app_error = Arc::clone(&lifecycle_error);
        let workspace = self.workspace;
        let native_options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([
                STORYBOOK_VIEWPORT_WIDTH as f32,
                STORYBOOK_VIEWPORT_HEIGHT as f32,
            ]),
            ..eframe::NativeOptions::default()
        };
        let native = eframe::run_native(
            "KLE Storybook",
            native_options,
            Box::new(move |_| native::create(app_error, frame_limit, &workspace)),
        );
        finish_native(&lifecycle_error, native)
    }

    pub fn run_smoke(&self, mut host: StorybookHost) -> Result<(), Box<dyn std::error::Error>> {
        for _ in 0..self.frames {
            host.probe_functional_frame()?;
        }
        Ok(())
    }

    pub(crate) fn run_component_smoke(
        &self,
        mut host: StorybookHost,
    ) -> Result<(), Box<dyn std::error::Error>> {
        host.write_live_artifact(Path::new("target/kle-storybook-smoke"), self.frames)
    }
}

struct StorybookWindowApp {
    host: StorybookHost,
    frame_limit: Option<usize>,
    frames_rendered: usize,
    lifecycle_error: Arc<Mutex<Option<WindowLifecycleFailure>>>,
    coordinator: coordinator::NativeCoordinator,
}

impl eframe::App for StorybookWindowApp {
    #[cfg(feature = "native-acceptance")]
    fn raw_input_hook(&mut self, _context: &egui::Context, input: &mut egui::RawInput) {
        self.coordinator.observe_raw_input(input);
    }

    fn logic(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.advance_native(context);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.render_interactive(ui);
    }

    fn on_exit(&mut self) {
        if has_failure(&self.lifecycle_error) {
            self.host.projection.cancel_unforwarded();
            return;
        }
        if let Err(error) = self.coordinator.flush_on_exit(&mut self.host) {
            self.host.projection.cancel_unforwarded();
            record_first(&self.lifecycle_error, error);
        }
        #[cfg(feature = "native-acceptance")]
        if !has_failure(&self.lifecycle_error)
            && let Err(error) = self.coordinator.require_native_evidence()
        {
            record_first(&self.lifecycle_error, error);
        }
    }
}

impl StorybookWindowApp {
    fn advance_native(&mut self, context: &egui::Context) {
        if !has_failure(&self.lifecycle_error)
            && let Err(error) = self.coordinator.advance(&mut self.host, context)
        {
            self.fail_lifecycle(context, error);
        }
    }

    fn render_interactive(&mut self, ui: &mut egui::Ui) {
        if has_failure(&self.lifecycle_error) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if let Err(error) = self.try_render_interactive(ui) {
            self.fail_lifecycle(ui.ctx(), error);
        }
    }

    fn try_render_interactive(&mut self, ui: &mut egui::Ui) -> Result<(), WindowLifecycleFailure> {
        let claimed = self.coordinator.show(&mut self.host, ui)?;
        if claimed {
            self.finish_frame(ui.ctx());
        }
        Ok(())
    }

    fn fail_lifecycle(&mut self, context: &egui::Context, error: WindowLifecycleFailure) {
        self.host.projection.cancel_unforwarded();
        record_first(&self.lifecycle_error, error);
        context.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn finish_frame(&mut self, context: &egui::Context) {
        self.frames_rendered = self.frames_rendered.saturating_add(1);
        match self.frame_limit {
            Some(_) if reached_frame_limit(self.frame_limit, self.frames_rendered) => {
                context.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Some(_) => context.request_repaint(),
            None => {}
        }
    }
}

fn reached_frame_limit(limit: Option<usize>, rendered: usize) -> bool {
    limit.is_some_and(|limit| rendered >= limit)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "window/coordinator_tests.rs"]
mod coordinator_tests;

#[cfg(test)]
#[path = "window/coordinator_error_tests.rs"]
mod coordinator_error_tests;

#[cfg(test)]
#[path = "window/coordinator_text_tests.rs"]
mod coordinator_text_tests;

#[cfg(test)]
#[path = "window/lifecycle_tests/mod.rs"]
mod lifecycle_tests;

#[cfg(all(test, target_os = "macos", feature = "native-acceptance"))]
mod native_copy;
