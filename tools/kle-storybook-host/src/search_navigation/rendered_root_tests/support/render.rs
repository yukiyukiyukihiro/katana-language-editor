#![cfg(test)]

use super::TestResult;
use crate::search_navigation::rendered_root_tests::support::pass_results::PassResults;
use egui::{
    Event, Pos2, RawInput, Rect, Vec2,
    accesskit::{Role, TreeUpdate},
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
};

const HEIGHT: f32 = crate::projection::VIEWPORT_HEIGHT as f32;
const WIDTH: f32 = crate::projection::VIEWPORT_WIDTH as f32;

#[cfg(test)]
pub(crate) fn render(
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

pub(super) fn access_tree(mut output: egui::FullOutput) -> TestResult<TreeUpdate> {
    output.textures_delta.clear();
    output
        .platform_output
        .accesskit_update
        .take()
        .ok_or_else(|| "root frame omitted AccessKit TreeUpdate".into())
}

pub(super) struct GutterTarget {
    pub row: usize,
    pub label: String,
    pub bounds: egui::Rect,
}

pub(super) fn last_visible_gutter_button(
    update: &TreeUpdate,
    viewport: egui::accesskit::Rect,
) -> TestResult<GutterTarget> {
    let targets = update
        .nodes
        .iter()
        .filter_map(|(_, node)| {
            if node.role() != Role::Button || node.is_disabled() {
                return None;
            }
            let label = node.label()?.to_string();
            let row = match label.parse::<usize>() {
                Ok(row) => row,
                Err(error) => {
                    let _ = error;
                    return None;
                }
            };
            Some(GutterTarget {
                row,
                label,
                bounds: node_rect(node)?,
            })
        })
        .collect::<Vec<_>>();
    choose_last_visible_gutter_button(&targets, viewport).ok_or_else(|| {
        "no enabled non-first numeric gutter Button fully inside the editor viewport".into()
    })
}

fn choose_last_visible_gutter_button(
    targets: &[GutterTarget],
    viewport: egui::accesskit::Rect,
) -> Option<GutterTarget> {
    targets
        .iter()
        .filter(|target| {
            let min_y = target.bounds.min.y;
            let max_y = target.bounds.max.y;
            target.row > 1
                && target.bounds.is_finite()
                && target.bounds.is_positive()
                && min_y >= viewport.y0 as f32
                && max_y <= viewport.y1 as f32
        })
        .max_by_key(|target| target.row)
        .map(|target| GutterTarget {
            row: target.row,
            label: target.label.clone(),
            bounds: target.bounds,
        })
}

pub(super) fn button_by_label(update: &TreeUpdate, label: &str) -> TestResult<GutterTarget> {
    update
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.role() == Role::Button && node.label() == Some(label))
                .then(|| {
                    Some(GutterTarget {
                        row: match label.parse() {
                            Ok(row) => row,
                            Err(error) => {
                                let _ = error;
                                return None;
                            }
                        },
                        label: label.into(),
                        bounds: node_rect(node)?,
                    })
                })
                .flatten()
        })
        .ok_or_else(|| format!("rendered gutter Button {label:?} not found").into())
}

pub(super) fn editor_bounds(update: &TreeUpdate) -> TestResult<egui::accesskit::Rect> {
    update
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.role() == Role::MultilineTextInput
                && node.label() == Some("KLE functional editor"))
            .then(|| node.bounds())
            .flatten()
        })
        .ok_or_else(|| "KUC text editor AccessKit bounds missing".into())
}

pub(super) fn visible_button(update: &TreeUpdate, label: &str) -> bool {
    update.nodes.iter().any(|(_, node)| {
        node.role() == Role::Button && node.label() == Some(label) && node_rect(node).is_some()
    })
}

pub(super) fn assert_target_visible(
    before: egui::Rect,
    after: egui::Rect,
    viewport: egui::accesskit::Rect,
) {
    assert!(after.height() > 0.0, "rendered gutter Button has no height");
    assert!(
        after.min.y >= viewport.y0 as f32 && after.max.y <= viewport.y1 as f32,
        "rendered gutter Button is outside the editor AccessKit bounds"
    );
    assert!(
        after.min.y < before.min.y,
        "rendered gutter Button did not move upward after the KUC scroll"
    );
}

fn node_rect(node: &egui::accesskit::Node) -> Option<egui::Rect> {
    let bounds = node.bounds()?;
    Some(Rect::from_min_max(
        Pos2::new(bounds.x0 as f32, bounds.y0 as f32),
        Pos2::new(bounds.x1 as f32, bounds.y1 as f32),
    ))
}

pub(super) fn pointer_move(bounds: egui::Rect) -> Vec<Event> {
    let position = bounds.center();
    vec![Event::PointerMoved(position)]
}

pub(super) fn pointer_press(bounds: egui::Rect) -> Vec<Event> {
    vec![Event::PointerButton {
        pos: bounds.center(),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Default::default(),
    }]
}

pub(super) fn pointer_release(bounds: egui::Rect) -> Vec<Event> {
    vec![Event::PointerButton {
        pos: bounds.center(),
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Default::default(),
    }]
}

fn input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT))),
        events,
        ..Default::default()
    }
}
