#![cfg(test)]

use super::fixture::{TestResult, create_host};
use crate::search_navigation::rendered_root_tests::support::transport::Dispatch;
use crate::{FunctionalEditorHost, HistoryBinding, HistoryObservation, LeaseProvider};
use egui::{Context, Event, RawInput};
use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;
use std::path::PathBuf;

#[path = "idle_editor/passes.rs"]
mod passes;
#[path = "idle_editor/render.rs"]
mod render;

pub(super) struct IdleFixture {
    _directory: tempfile::TempDir,
    pub(super) path: PathBuf,
    pub(super) host: FunctionalEditorHost,
    pub(super) binding: HistoryBinding,
    pub(super) editor: EguiTextCommandSurfaceEditor<LeaseProvider>,
    context: Context,
    root_identity: Option<String>,
}

impl IdleFixture {
    pub(super) fn idle() -> TestResult<(Self, Dispatch)> {
        let (directory, path, host) = create_host()?;
        let binding = host.history_binding(uuid::Uuid::new_v4());
        let editor = EguiTextCommandSurfaceEditor::new(LeaseProvider::new(host.clone()))
            .map_err(|error| format!("retain idle editor: {error:?}"))?;
        let mut fixture = Self {
            _directory: directory,
            path,
            host,
            binding,
            editor,
            context: Context::default(),
            root_identity: None,
        };
        let mut dispatch = Dispatch;
        fixture.focus(&mut dispatch)?;
        Ok((fixture, dispatch))
    }

    pub(super) fn idle_observation(
        &mut self,
        dispatch: &mut Dispatch,
        events: Vec<Event>,
    ) -> TestResult<HistoryObservation> {
        let pass = self.pass(dispatch, events)?;
        let after = pass.closed.ui_selection_after_input().clone();
        Ok(HistoryObservation::new(
            1.0,
            self.binding,
            pass.before,
            after,
        ))
    }

    pub(super) fn closed(
        &mut self,
        dispatch: &mut Dispatch,
        events: Vec<Event>,
    ) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
        Ok(self.pass(dispatch, events)?.closed)
    }

    fn pass(&mut self, dispatch: &mut Dispatch, events: Vec<Event>) -> TestResult<passes::Pass> {
        let (pass, _) = render::render(&self.context, &mut self.editor, dispatch, events)?;
        let identity = pass.receipt.root_identity();
        if let Some(expected) = &self.root_identity {
            assert_eq!(identity, expected);
        } else {
            self.root_identity = Some(identity.to_owned());
        }
        Ok(pass)
    }

    fn focus(&mut self, dispatch: &mut Dispatch) -> TestResult {
        let first = self.closed(dispatch, Vec::new())?;
        let mut continuation = first
            .interaction_locator()
            .begin_text_focus()
            .map_err(|error| format!("idle focus locator: {error:?}"))?;
        loop {
            let mut input = RawInput::default();
            continuation
                .apply_to_raw_input_once(&mut input)
                .map_err(|error| format!("idle focus input: {error:?}"))?;
            let closed = self.closed(dispatch, input.events)?;
            let Some(next) = continuation
                .advance(closed.interaction_locator())
                .map_err(|error| format!("idle focus advance: {error:?}"))?
            else {
                break;
            };
            continuation = next;
        }
        assert!(self.editor.ui_selection_before_input().snapshot().is_some());
        Ok(())
    }
}
