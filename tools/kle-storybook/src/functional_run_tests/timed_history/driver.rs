#![cfg(test)]

use super::{FunctionalRunState, TestResult};
use crate::host_types::StorybookHost;
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucUiSelectionAvailability,
};
use kle_storybook_host::{ActiveDocumentView, WorkspaceAppOwner};
use std::{cell::RefCell, ops::Range, path::PathBuf, rc::Rc};

pub(super) const SEED: &str = "seed";
pub(super) const FIRST_TIME: f64 = 2.0;
pub(super) const NEXT_TIME: f64 = 2.1;
pub(super) const UNDO_TIME: f64 = 2.2;
pub(super) const IDLE_TIME: f64 = 3.1;
pub(super) const STABLE_TEXT_TIME: f64 = 3.2;
pub(super) const STABLE_UNDO_TIME: f64 = 3.3;
pub(super) const NAVIGATION_TIME: f64 = 4.0;
pub(super) const NAVIGATION_STEP: f64 = 0.1;
pub(super) const PREFERRED_IDLE_TIME: f64 = 5.0;
pub(super) const PREFERRED_TEXT_TIME: f64 = 5.1;
pub(super) const PREFERRED_UNDO_TIME: f64 = 5.2;
pub(super) const PREFERRED_DOWN_TIME: f64 = 5.4;
const FOCUS_TIME: f64 = 1.0;
const SELECT_TIME: f64 = 1.1;

pub(super) struct Scenario {
    host: StorybookHost,
    owner: Rc<RefCell<WorkspaceAppOwner>>,
    document: PathBuf,
    seed: String,
    last_document_values: Vec<String>,
    _directory: tempfile::TempDir,
}

impl Scenario {
    pub(super) fn deferred(seed: &str) -> TestResult<Self> {
        let mut scenario = Self::new(seed)?;
        let workspace = scenario
            .host
            .workspace
            .as_ref()
            .ok_or("workspace missing")?;
        scenario.host.projection =
            crate::root_runtime::WorkspaceProjection::deferred(workspace.provider())
                .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
        Ok(scenario)
    }

    pub(super) fn new(seed: &str) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let document = directory.path().join("document.md");
        std::fs::write(&document, seed)?;
        let document = std::fs::canonicalize(document)?;
        let host = StorybookHost::functional_workspace(directory.path())?;
        host.functional_context()?.enable_accesskit();
        let owner = Rc::clone(&host.workspace.as_ref().ok_or("workspace missing")?.owner);
        Ok(Self {
            host,
            owner,
            document,
            seed: seed.to_owned(),
            last_document_values: Vec::new(),
            _directory: directory,
        })
    }

    pub(super) fn frame(
        &mut self,
        time: f64,
        events: Vec<egui::Event>,
    ) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
        let mut input = FunctionalRunState::input();
        input.time = Some(time);
        input.events = events;
        self.raw_frame(input)
    }

    fn raw_frame(
        &mut self,
        input: egui::RawInput,
    ) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
        let observed = self.host.input_observed_frame(input, |_| Ok(()))?;
        self.last_document_values =
            ax_document_values(observed.accesskit.as_ref()).map_err(std::io::Error::other)?;
        Ok(observed.into_closed())
    }

    pub(super) fn focus_and_select(&mut self) -> TestResult {
        let first = self.frame(FOCUS_TIME, Vec::new())?;
        let mut step = first.interaction_locator().begin_text_focus()?;
        loop {
            let mut input = FunctionalRunState::input();
            input.time = Some(FOCUS_TIME);
            step.apply_to_raw_input_once(&mut input)?;
            let frame = self.raw_frame(input)?;
            match step.advance(frame.interaction_locator())? {
                Some(next) => step = next,
                None => {
                    assert_eq!(
                        frame.ui_selection_after_input().availability(),
                        KucUiSelectionAvailability::FocusedEditable,
                        "the KUC focus continuation must focus the real document before history input"
                    );
                    break;
                }
            }
        }
        self.frame(SELECT_TIME, FunctionalRunState::select_all())?;
        Ok(())
    }

    pub(super) fn check(&self, expected: &str, selection: Range<usize>) -> TestResult {
        self.check_document(expected, selection, true)
    }

    pub(super) fn check_document(
        &self,
        expected: &str,
        selection: Range<usize>,
        require_clear_notice: bool,
    ) -> TestResult {
        let owner = self.owner.try_borrow()?;
        let view = owner.view();
        if require_clear_notice {
            assert!(view.document_error.is_none());
        } else {
            assert_eq!(
                view.document_error,
                Some(kle_storybook_host::HostError::MixedEditAndHistory.to_string())
            );
        }
        let ActiveDocumentView::Text { path, state } = view.active else {
            return Err("active text missing".into());
        };
        assert_eq!(path, self.document);
        assert_eq!(state.text, expected);
        assert_eq!(
            state.selection,
            ByteSelection::new(selection.start, selection.end)
        );
        assert_eq!(std::fs::read_to_string(&self.document)?, self.seed);
        self.host.diagnostics.ensure_active()?;
        Ok(())
    }

    pub(super) fn check_input_text(&self, expected: &str) {
        assert_eq!(self.last_document_values, vec![expected.to_owned()]);
    }
}

fn ax_document_values(update: Option<&egui::accesskit::TreeUpdate>) -> Result<Vec<String>, String> {
    let update = update.ok_or("missing AccessKit update")?;
    Ok(update
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::accesskit::Role::MultilineTextInput)
        .filter_map(|(_, node)| node.value().map(str::to_owned))
        .collect())
}
