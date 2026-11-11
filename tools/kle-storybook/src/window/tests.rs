use super::{StorybookWindowApp, reached_frame_limit, take_lifecycle_error};
use crate::host_types::{STORYBOOK_VIEWPORT_HEIGHT, STORYBOOK_VIEWPORT_WIDTH, StorybookHost};
use eframe::egui;
use std::sync::{Arc, Mutex};

const EXPECTED_DISCARDED_PASSES: usize = 2;
const EXPECTED_NEXT_FRAME: u64 = 2;
const INITIAL_RENDERED_FRAMES: usize = 0;
const FIRST_RENDERED_FRAME: usize = 1;
const NEXT_RENDERED_FRAME: usize = 2;

#[test]
fn rendering_failure_is_not_a_successful_exit() {
    let regression = crate::app_update_fence::FrameRegression {
        last: NEXT_RENDERED_FRAME as u64,
        attempted: FIRST_RENDERED_FRAME as u64,
    };
    let result = take_lifecycle_error(&Mutex::new(Some(super::WindowLifecycleFailure::Frame(
        crate::root_runtime::RawDebugError::new(regression),
    ))));
    assert!(matches!(result, Err(error) if error.lifecycle.is_some()));
    assert!(take_lifecycle_error(&Mutex::new(None)).is_ok());
}

#[test]
fn interactive_default_never_reaches_a_frame_limit() {
    for frames in [0, 120, 121, usize::MAX] {
        assert!(!reached_frame_limit(None, frames));
    }
}

#[test]
fn explicit_limit_closes_only_at_its_boundary() {
    assert!(!reached_frame_limit(Some(2), 1));
    assert!(reached_frame_limit(Some(2), 2));
    assert!(reached_frame_limit(Some(2), 3));
}

#[test]
fn discarded_passes_share_one_frame_and_next_run_ui_advances_it()
-> Result<(), Box<dyn std::error::Error>> {
    let (_directory, mut app) = headless_app()?;
    let context = egui::Context::default();
    let output = context.run_ui(storybook_input(), |_| {});
    output.drop_without_applying_deltas();

    let pass_frames = render_discarded_frame(&context, &mut app);
    assert!(pass_frames.len() >= EXPECTED_DISCARDED_PASSES);
    assert!(pass_frames.iter().all(|frame| *frame == 1));
    assert_eq!(app.frames_rendered, FIRST_RENDERED_FRAME);
    assert!(matches!(app.lifecycle_error.lock(), Ok(slot) if slot.is_none()));

    let next_frame = render_next_frame(&context, &mut app);
    assert_eq!(next_frame, Some(EXPECTED_NEXT_FRAME));
    assert_eq!(app.frames_rendered, NEXT_RENDERED_FRAME);
    assert!(matches!(app.lifecycle_error.lock(), Ok(slot) if slot.is_none()));
    Ok(())
}

fn headless_app() -> Result<(tempfile::TempDir, StorybookWindowApp), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let app = StorybookWindowApp {
        host: StorybookHost::functional_workspace(directory.path())?,
        frame_limit: None,
        frames_rendered: INITIAL_RENDERED_FRAMES,
        lifecycle_error: Arc::new(Mutex::new(None)),
        coordinator: Default::default(),
    };
    Ok((directory, app))
}

fn storybook_input() -> egui::RawInput {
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

fn render_discarded_frame(context: &egui::Context, app: &mut StorybookWindowApp) -> Vec<u64> {
    let mut pass_frames = Vec::new();
    let output = context.run_ui(storybook_input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
        pass_frames.push(ui.ctx().cumulative_frame_nr());
        if pass_frames.len() < EXPECTED_DISCARDED_PASSES {
            ui.ctx().request_discard("exercise discarded pass");
        }
    });
    output.drop_without_applying_deltas();
    pass_frames
}

fn render_next_frame(context: &egui::Context, app: &mut StorybookWindowApp) -> Option<u64> {
    let mut next_frame = None;
    let output = context.run_ui(storybook_input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
        next_frame = Some(ui.ctx().cumulative_frame_nr());
    });
    output.drop_without_applying_deltas();

    next_frame
}
