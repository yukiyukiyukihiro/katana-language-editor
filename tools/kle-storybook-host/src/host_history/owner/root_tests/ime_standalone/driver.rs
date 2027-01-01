#![cfg(test)]

use super::TestResult;
use crate::search_navigation::rendered_root_tests::support::{
    pass_results::PassResults, transport::Dispatch,
};
use crate::{FunctionalEditorHost, LeaseProvider};
use egui::{Context, Event, FullOutput, RawInput};
use katana_language_editor_egui::{
    BoundInputSession, EguiTextCommandSurfaceEditor, ForwardedObservedKucFrame,
};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;
use std::{fs, path::PathBuf};

type Session = BoundInputSession<LeaseProvider>;
pub(super) struct Pass {
    pub(super) before_present: bool,
    pub(super) closed: EguiTextCommandSurfaceHostRootFrame,
    pub(super) output: FullOutput,
}
const INITIAL_TIME: f64 = 1.0;
const FRAME_INTERVAL: f64 = 0.1;
const SEED: &str = "seed body";

pub(super) struct Fixture {
    pub(super) host: FunctionalEditorHost,
    pub(super) session: Session,
    path: PathBuf,
    disk: Vec<u8>,
    context: Context,
    time: f64,
    root_identity: Option<String>,
    _directory: tempfile::TempDir,
}

impl Fixture {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("history-owner.md");
        fs::write(&path, SEED)?;
        let host = FunctionalEditorHost::with_file(&path, false)?;
        let editor = EguiTextCommandSurfaceEditor::new(LeaseProvider::new(host.clone()))
            .map_err(debug_error)?;
        let context = Context::default();
        context.enable_accesskit();
        Ok(Self {
            host,
            session: BoundInputSession::retained(editor),
            disk: fs::read(&path)?,
            path,
            context,
            time: INITIAL_TIME,
            root_identity: None,
            _directory: directory,
        })
    }

    pub(super) fn step(&mut self, events: Vec<Event>) -> TestResult<Pass> {
        let starting_view = self.session.ui_selection_before_input();
        let result = sealed_complete(&self.context, &mut self.session, input(self.time, events));
        let (observed, output) = result.map_err(|error| {
            format!(
                "frame {}: start={starting_view:?}, current_root={:?}: {error}",
                self.time,
                self.session.ui_selection_before_input()
            )
        })?;
        let (before, closed, receipt) = observed.into_parts();
        assert!(receipt.consumed_once());
        let identity = receipt.root_identity();
        if let Some(expected) = &self.root_identity {
            assert_eq!(identity, expected);
        } else {
            self.root_identity = Some(identity.to_owned());
        }
        self.time += FRAME_INTERVAL;
        self.assert_disk()?;
        Ok(Pass {
            before_present: before.snapshot().is_some(),
            closed,
            output,
        })
    }

    pub(super) fn focus(&mut self) -> TestResult {
        let initial = self.step(Vec::new())?;
        let mut continuation = initial
            .closed
            .interaction_locator()
            .begin_text_focus()
            .map_err(debug_error)?;
        loop {
            let mut input = RawInput::default();
            continuation
                .apply_to_raw_input_once(&mut input)
                .map_err(debug_error)?;
            let pass = self.step(input.events)?;
            let next = continuation
                .advance(pass.closed.interaction_locator())
                .map_err(debug_error)?;
            let Some(next) = next else { break };
            continuation = next;
        }
        self.assert_focused()
    }

    fn assert_focused(&self) -> TestResult {
        assert!(
            self.session
                .ui_selection_before_input()
                .snapshot()
                .is_some()
        );
        assert_eq!(
            (self.host.state().undo_len, self.host.state().redo_len),
            (0, 0)
        );
        Ok(())
    }

    pub(super) fn assert_disk(&self) -> TestResult {
        assert_eq!(fs::read(&self.path)?, self.disk);
        Ok(())
    }
}

fn sealed_complete(
    context: &Context,
    session: &mut BoundInputSession<LeaseProvider>,
    input: RawInput,
) -> TestResult<(ForwardedObservedKucFrame, FullOutput)> {
    let key = session.begin_session().map_err(debug_error)?;
    let host = key.provider().host().clone();
    let (scope, projection) = host.begin_standalone_input(key)?;
    session.synchronize_stage(projection).map_err(debug_error)?;
    let mut passes = PassResults::default();
    let mut output = context.run_ui(input, |outer| {
        egui::CentralPanel::default().show(outer, |inner| {
            passes.record(session.show_current_unforwarded(inner));
        });
    });
    output.textures_delta.clear();
    let frame = passes.finish(output.platform_output.num_completed_passes)?;
    let mut dispatch = Dispatch;
    let pending = session.bind(frame, &mut dispatch).map_err(debug_error)?;
    let bound = scope.forward(pending).map_err(debug_error)?;
    assert!(bound.receipt().consumed_once());
    let (_, observed) = bound.complete()?;
    Ok((observed, output))
}

fn input(time: f64, events: Vec<Event>) -> RawInput {
    RawInput {
        time: Some(time),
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

pub(super) fn debug_error(error: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{error:?}"))
}
