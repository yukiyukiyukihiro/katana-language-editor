#![cfg(test)]

mod click;
mod host;
pub(crate) mod pass_results;
pub(crate) mod render;
pub(crate) mod transport;

use crate::host::FunctionalEditorHost;
use host::{HostFixture, next_lease, pending, pending_optional, terminal_ack};
use katana_ui_core::{
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactory,
    },
    text_surface::{
        TextSurfaceScrollAlignment, TextSurfaceScrollRequest,
        TextSurfaceScrollRequestAcknowledgement, TextSurfaceScrollTarget,
    },
};
use render::{
    GutterTarget, access_tree, editor_bounds, last_visible_gutter_button, render, visible_button,
};
use std::error::Error;
use transport::Dispatch;

const LINE_COUNT: usize = 240;
type TestResult<T = ()> = Result<T, Box<dyn Error>>;

pub(super) fn exercise(read_only: bool, make_dirty: bool) -> TestResult {
    RootCase::new(read_only, make_dirty).and_then(RootCase::execute)
}

struct RootCase {
    _directory: tempfile::TempDir,
    host: FunctionalEditorHost,
    state_before: crate::host::DocumentState,
    saved_revision_before: u64,
    path: std::path::PathBuf,
    file_before: Vec<u8>,
    context: egui::Context,
    root: EguiTextCommandSurfaceHostRoot,
    dispatch: Dispatch,
    viewport: egui::accesskit::Rect,
    target: Option<GutterTarget>,
}

impl RootCase {
    fn new(read_only: bool, make_dirty: bool) -> TestResult<Self> {
        let fixture = HostFixture::new(read_only, make_dirty, LINE_COUNT)?;
        let context = egui::Context::default();
        context.enable_accesskit();
        let root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(next_lease(&fixture.host)?)
            .map_err(|error| format!("{error:?}"))?;
        let mut case = Self {
            _directory: fixture._directory,
            host: fixture.host,
            state_before: fixture.state_before,
            saved_revision_before: fixture.saved_revision_before,
            path: fixture.path,
            file_before: fixture.file_before,
            context,
            root,
            dispatch: Dispatch,
            viewport: egui::accesskit::Rect::default(),
            target: None,
        };
        case.viewport = case.initial_frame()?;
        Ok(case)
    }

    fn initial_frame(&mut self) -> TestResult<egui::accesskit::Rect> {
        self.host
            .shared()
            .borrow()
            .search_navigation
            .assert_no_pending_terminal();
        let (frame, output) = render(&self.context, &mut self.root, Vec::new())?;
        let tree = access_tree(output)?;
        let viewport = editor_bounds(&tree)?;
        self.target = Some(last_visible_gutter_button(&tree, viewport)?);
        self.dispatch.forward(frame)?;
        Ok(viewport)
    }

    fn execute(mut self) -> TestResult {
        let target = self.target.take().ok_or("initial gutter target missing")?;
        assert!(target.row > 1, "must click a non-first rendered gutter row");
        let request = self.click_for_request(target.bounds)?;
        assert_eq!(
            request.target,
            TextSurfaceScrollTarget::LogicalRow {
                logical_row: target.row - 1
            }
        );
        assert_eq!(request.alignment, TextSurfaceScrollAlignment::Center);
        self.preserve_pending(&request)?;
        let (ack, tree) = self.acknowledge(&request)?;
        self.assert_ack_visible(&ack, &tree, &target)?;
        self.click_same_row(&request, &target.label)?;
        self.assert_unmodified()
    }

    fn preserve_pending(&mut self, request: &TextSurfaceScrollRequest) -> TestResult {
        for _ in 0..2 {
            self.root
                .synchronize_with_lease(next_lease(&self.host)?)
                .map_err(|error| format!("{error:?}"))?;
            assert_eq!(pending(&self.host)?.token, request.token);
        }
        Ok(())
    }

    fn acknowledge(
        &mut self,
        request: &TextSurfaceScrollRequest,
    ) -> TestResult<(
        TextSurfaceScrollRequestAcknowledgement,
        egui::accesskit::TreeUpdate,
    )> {
        self.root
            .synchronize_with_lease(next_lease(&self.host)?)
            .map_err(|error| format!("{error:?}"))?;
        let (frame, output) = render(&self.context, &mut self.root, Vec::new())?;
        let tree = access_tree(output)?;
        self.dispatch.forward(frame)?;
        Ok((terminal_ack(&self.host, &request.token)?, tree))
    }

    fn assert_ack_visible(
        &self,
        ack: &TextSurfaceScrollRequestAcknowledgement,
        tree: &egui::accesskit::TreeUpdate,
        target: &GutterTarget,
    ) -> TestResult {
        assert!(
            ack.scroll_y > 0,
            "KUC must report non-zero measured movement"
        );
        assert_eq!(ack.scroll_x, 0);
        let bounds = ack.target_bounds.ok_or("KUC ack omitted target bounds")?;
        assert!(
            bounds.height > 0,
            "KUC target bounds must have positive height"
        );
        let rendered = render::button_by_label(tree, &target.label)?;
        render::assert_target_visible(target.bounds, rendered.bounds, self.viewport);
        assert!(
            visible_button(tree, &target.label),
            "clicked gutter row must remain visible after scroll"
        );
        assert!(
            pending_optional(&self.host)?.is_none(),
            "ack must terminate the pending request"
        );
        Ok(())
    }

    fn click_same_row(&mut self, original: &TextSurfaceScrollRequest, label: &str) -> TestResult {
        self.root
            .synchronize_with_lease(next_lease(&self.host)?)
            .map_err(|error| format!("{error:?}"))?;
        let (frame, output) = render(&self.context, &mut self.root, Vec::new())?;
        let tree = access_tree(output)?;
        let moved = render::button_by_label(&tree, label)?;
        self.dispatch.forward(frame)?;
        let next = self.click_for_request(moved.bounds)?;
        assert_eq!(next.target, original.target);
        assert_ne!(
            next.token, original.token,
            "a new same-row click must get a new token"
        );
        Ok(())
    }

    fn assert_unmodified(&self) -> TestResult {
        assert_eq!(self.host.state(), self.state_before);
        assert_eq!(
            self.host.shared().borrow().saved_revision,
            self.saved_revision_before
        );
        assert_eq!(
            self.host.last_effect_error().as_deref(),
            Some("preserved notice")
        );
        assert_eq!(std::fs::read(&self.path)?, self.file_before);
        Ok(())
    }
}
