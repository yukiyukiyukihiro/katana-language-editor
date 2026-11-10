#![cfg(test)]

use super::host::pending;
use super::{RootCase, TestResult};
use crate::search_navigation::rendered_root_tests::support::render::{
    access_tree, pointer_move, pointer_press, pointer_release, render,
};
use katana_ui_core::text_surface::TextSurfaceScrollRequest;

impl RootCase {
    pub(super) fn click_for_request(
        &mut self,
        bounds: egui::Rect,
    ) -> TestResult<TextSurfaceScrollRequest> {
        self.assert_visible_gutter(bounds);
        let move_frame = render(&self.context, &mut self.root, pointer_move(bounds))?;
        access_tree(move_frame.1)?;
        self.dispatch.forward(move_frame.0)?;
        let press_frame = render(&self.context, &mut self.root, pointer_press(bounds))?;
        access_tree(press_frame.1)?;
        self.dispatch.forward(press_frame.0)?;
        let request = pending(&self.host)?;
        let release_frame = render(&self.context, &mut self.root, pointer_release(bounds))?;
        access_tree(release_frame.1)?;
        self.dispatch.forward(release_frame.0)?;
        let released = pending(&self.host)?;
        assert_eq!(
            released.target, request.target,
            "release must leave the request pending"
        );
        assert_eq!(
            released.token, request.token,
            "one click must not queue twice"
        );
        Ok(released)
    }

    fn assert_visible_gutter(&self, bounds: egui::Rect) {
        assert!(
            bounds.is_finite() && bounds.is_positive(),
            "invalid gutter AX bounds"
        );
        assert!(
            bounds.min.y >= self.viewport.y0 as f32 && bounds.max.y <= self.viewport.y1 as f32,
            "gutter AX target {bounds:?} must be inside editor viewport {:?}",
            self.viewport
        );
    }
}
