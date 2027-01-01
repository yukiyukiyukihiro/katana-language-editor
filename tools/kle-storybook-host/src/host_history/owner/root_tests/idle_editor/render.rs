#![cfg(test)]

use super::super::fixture::TestResult;
use super::passes::Pass;
use crate::LeaseProvider;
use crate::host_history::owner::tests::root_tests::idle_editor::passes::ClosedPasses;
use crate::search_navigation::rendered_root_tests::support::transport::Dispatch;
use egui::{Context, Event, FullOutput, RawInput};
use katana_language_editor_egui::EguiTextCommandSurfaceEditor;

pub(super) fn render(
    context: &Context,
    editor: &mut EguiTextCommandSurfaceEditor<LeaseProvider>,
    dispatch: &mut Dispatch,
    events: Vec<Event>,
) -> TestResult<(Pass, FullOutput)> {
    let mut frame = ClosedPasses::new();
    let mut output = context.run_ui(input(events), |outer| {
        egui::CentralPanel::default().show(outer, |inner| {
            frame.record(
                editor.ui_selection_before_input(),
                editor.show_with_closed_frame(inner, dispatch),
            );
        });
    });
    output.textures_delta.clear();
    let frame = frame.finish(output.platform_output.num_completed_passes)?;
    Ok((frame, output))
}

fn input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::Vec2::new(
                crate::projection::VIEWPORT_WIDTH as f32,
                crate::projection::VIEWPORT_HEIGHT as f32,
            ),
        )),
        events,
        ..Default::default()
    }
}
