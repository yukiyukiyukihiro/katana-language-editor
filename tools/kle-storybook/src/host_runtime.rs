use crate::args::StorybookMode;
use crate::host_types::{STORYBOOK_VIEWPORT_HEIGHT, STORYBOOK_VIEWPORT_WIDTH, StorybookHost};
use crate::search_motion_sequence::SearchMotionSequence;
use std::path::Path;

impl StorybookHost {
    pub(crate) fn render_live_frame(
        &mut self,
        output_dir: &Path,
        stage_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let context = egui::Context::default();
        let (root, artifact) = self.run_captured(
            &context,
            live_raw_input(),
            true,
            Some((output_dir, stage_id)),
        )?;
        let artifact = artifact.ok_or(crate::root_runtime::AppDomainError::WrongStage)?;
        root.with_artifact(artifact)
            .validate_live_evidence()
            .map_err(Into::into)
    }

    pub(crate) fn run_live_check(
        &mut self,
        _mode: StorybookMode,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.render_live_frame(Path::new("target/kle-storybook-live"), "check-0000")
    }

    pub(crate) fn write_live_artifact(
        &mut self,
        output_dir: &Path,
        frames: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let frame_count = frames.max(1);
        for frame in 0..frame_count {
            self.render_live_frame(output_dir, &format!("frame-{frame:04}"))?;
        }
        Ok(())
    }

    pub(crate) fn write_search_motion_sequence(
        &mut self,
        output: &Path,
        frames: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        SearchMotionSequence::write(self, output, frames)
    }
}

fn live_raw_input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(
                STORYBOOK_VIEWPORT_WIDTH as f32,
                STORYBOOK_VIEWPORT_HEIGHT as f32,
            ),
        )),
        ..egui::RawInput::default()
    }
}
