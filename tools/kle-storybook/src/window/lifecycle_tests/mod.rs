use super::StorybookWindowApp;
use crate::host_types::{STORYBOOK_VIEWPORT_HEIGHT, STORYBOOK_VIEWPORT_WIDTH};
use std::path::PathBuf;

mod diagnostic_consumer;
mod failures;
mod fixture;
mod frames;
mod idle_reports;
mod queue;
mod root;
mod unsupported;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const MIDDLE_PENDING_INDEX: usize = 3;
const LAST_PENDING_INDEX: usize = 4;
const DOCUMENT_COUNT: usize = 5;
const OPEN_QUEUE_INPUT_INDICES: &[usize] = &[1, 2, MIDDLE_PENDING_INDEX, LAST_PENDING_INDEX];

struct Fixture {
    directory: tempfile::TempDir,
    app: StorybookWindowApp,
    paths: Vec<PathBuf>,
}

fn input() -> egui::RawInput {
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
