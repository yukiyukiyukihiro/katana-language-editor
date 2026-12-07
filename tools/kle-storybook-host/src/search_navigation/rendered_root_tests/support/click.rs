#![cfg(test)]

use super::host::{pending, pending_optional};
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
        assert!(
            pending_optional(&self.host)?.is_none(),
            "press alone must not activate the row"
        );
        let release_frame = render(&self.context, &mut self.root, pointer_release(bounds))?;
        access_tree(release_frame.1)?;
        self.dispatch.forward(release_frame.0)?;
        let request = pending(&self.host)?;
        let idle = render(&self.context, &mut self.root, Vec::new())?;
        access_tree(idle.1)?;
        self.dispatch.forward(idle.0)?;
        assert_eq!(
            pending(&self.host)?,
            request,
            "one click must not queue twice"
        );
        Ok(request)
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
