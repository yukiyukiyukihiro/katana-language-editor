use super::super::*;
use super::{Fixture, draw};
use katana_language_editor_egui::{BoundInputSession, StageUnforwardedInput};
use kle_storybook_host::{
    WorkspaceDialogLabels, WorkspaceEffectLog, WorkspaceEffectOutcome, WorkspaceInputScope,
};
use std::path::PathBuf;

pub(in super::super) struct Pending {
    pub(in super::super) staging: WorkspaceInputScope,
    pub(in super::super) frame: StageUnforwardedInput<WorkspaceLeaseProvider>,
}

pub(in super::super) struct BoundFixture {
    pub(super) _directory: tempfile::TempDir,
    pub(super) path: PathBuf,
    pub(in super::super) host: FunctionalEditorHost,
    pub(in super::super) provider: WorkspaceLeaseProvider,
    pub(in super::super) session: Box<BoundInputSession<WorkspaceLeaseProvider>>,
    pub(in super::super) context: egui::Context,
    pub(in super::super) log: WorkspaceEffectLog,
    pub(in super::super) selected: KucUiSelectionSnapshot,
}

impl BoundFixture {
    pub(in super::super) fn observed() -> TestResult<Self> {
        let mut fixture = Fixture::new()?.bind();
        fixture.frame(FIRST_TIME, vec![egui::Event::Text("a".into())], "a")?;
        Ok(fixture)
    }

    pub(in super::super) fn draw(
        &mut self,
        time: f64,
        events: Vec<egui::Event>,
        expected: &str,
    ) -> TestResult<Pending> {
        let key = self.session.begin_session().map_err(debug_error)?;
        let (staging, projection) = self
            .provider
            .begin_workspace_input(key, &WorkspaceDialogLabels::english())?;
        self.session
            .synchronize_stage(projection)
            .map_err(debug_error)?;
        let frame = draw(&self.context, input(time, events), expected, |ui| {
            self.session.show_current_unforwarded(ui)
        })?;
        assert!(self.log.drain().is_empty(), "draw must not deliver effects");
        Ok(Pending { staging, frame })
    }

    pub(in super::super) fn complete(
        &mut self,
        pending: Pending,
    ) -> TestResult<katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame>
    {
        let mut forwarder = StorybookGenericRootForwarder::default();
        let input = self
            .session
            .bind(pending.frame, &mut forwarder)
            .map_err(debug_error)?;
        let bound = pending
            .staging
            .forward_runtime(input)
            .map_err(debug_error)?;
        assert!(bound.receipt().consumed_once());
        forwarder.into_evidence().map_err(debug_error)?;
        let (_, closed, _) = bound.complete()?.into_parts();
        assert!(matches!(
            self.log.drain().as_slice(),
            [WorkspaceEffectOutcome::Applied]
        ));
        Ok(closed)
    }

    pub(in super::super) fn frame(
        &mut self,
        time: f64,
        events: Vec<egui::Event>,
        expected: &str,
    ) -> TestResult {
        let pending = self.draw(time, events, expected)?;
        self.complete(pending)?;
        Ok(())
    }

    pub(in super::super) fn redo(&mut self, expected_input: &str) -> TestResult {
        let redo = FunctionalRunState::key(
            egui::Key::Z,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        );
        self.frame(NEXT_TIME + REDO_DELAY, redo, expected_input)
    }

    pub(in super::super) fn disk(&self) -> TestResult {
        assert_eq!(std::fs::read_to_string(&self.path)?, SEED);
        Ok(())
    }
}

const REDO_DELAY: f64 = 0.2;
