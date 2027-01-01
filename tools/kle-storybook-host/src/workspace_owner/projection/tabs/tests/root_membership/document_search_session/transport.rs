#![cfg(test)]

use super::{Scenario, TestResult};
use crate::search_navigation::rendered_root_tests::support::{render, transport::Dispatch};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;

pub(super) fn deliver_input(case: &mut Scenario, events: Vec<egui::Event>) -> TestResult {
    let (frame, _) = render::render(&case.context, &mut case.root, events)?;
    deliver(frame)
}

pub(super) fn deliver(frame: EguiTextCommandSurfaceHostRootFrame) -> TestResult {
    let mut dispatch = Dispatch;
    dispatch.forward(frame)
}

pub(super) fn click(case: &mut Scenario, pos: egui::Pos2) -> TestResult {
    deliver_input(case, vec![egui::Event::PointerMoved(pos)])?;
    for pressed in [true, false] {
        deliver_input(
            case,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }],
        )?;
    }
    Ok(())
}
