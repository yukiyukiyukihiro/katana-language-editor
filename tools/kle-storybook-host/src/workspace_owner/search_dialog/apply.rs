use super::plan::{DialogAction, FramePlan};
use super::{DialogMode, WorkspaceDialogError, WorkspaceDialogOutcome, WorkspaceSearchDialog};
use crate::{SelectionIntent, WorkspaceAppOwner, WorkspaceSearchSnapshot};
use katana_ui_core::egui::text_command_surface::SelectionDialogEvent;

impl WorkspaceSearchDialog {
    pub fn apply_frame(
        &mut self,
        owner: &mut WorkspaceAppOwner,
        events: &[SelectionDialogEvent],
        workspace: Option<&WorkspaceSearchSnapshot>,
    ) -> Result<Vec<WorkspaceDialogOutcome>, WorkspaceDialogError> {
        let plan = self.plan(events)?;
        self.apply_inputs(&plan, workspace)?;
        let mut outcomes = Vec::with_capacity(plan.actions.len());
        for action in plan.actions {
            outcomes.push(self.apply_action(owner, action, workspace)?);
        }
        Ok(outcomes)
    }

    fn apply_inputs(
        &mut self,
        plan: &FramePlan,
        workspace: Option<&WorkspaceSearchSnapshot>,
    ) -> Result<(), WorkspaceDialogError> {
        let revision = self
            .displayed
            .as_ref()
            .ok_or(WorkspaceDialogError::MissingProjection)?
            .revision;
        let active_mode = plan.active_mode;
        if !plan.filename.is_empty() || active_mode == DialogMode::Filename {
            self.filename
                .apply_input_frame(&plan.filename, revision, workspace)?;
        }
        if !plan.markdown.is_empty() || active_mode == DialogMode::Markdown {
            self.markdown
                .apply_input_frame(&plan.markdown, revision, workspace)?;
        }
        Ok(())
    }

    fn apply_action(
        &mut self,
        owner: &mut WorkspaceAppOwner,
        action: DialogAction,
        workspace: Option<&WorkspaceSearchSnapshot>,
    ) -> Result<WorkspaceDialogOutcome, WorkspaceDialogError> {
        match action {
            DialogAction::Mode(mode) => self.active_mode = mode,
            DialogAction::History(event) => return self.apply_history(event, workspace),
            DialogAction::Filename(path) => return self.select_filename(owner, path),
            DialogAction::Markdown(path, line) => {
                let operation = owner.select_document_and_jump(&path, line)?;
                self.invalidate_display();
                return Ok(WorkspaceDialogOutcome::Selection(operation));
            }
            DialogAction::Close => {
                owner.set_search_modal_open(false)?.binding_epoch?;
                self.invalidate_display();
                return Ok(WorkspaceDialogOutcome::Closed);
            }
        }
        Ok(WorkspaceDialogOutcome::Updated)
    }

    fn apply_history(
        &mut self,
        event: SelectionDialogEvent,
        workspace: Option<&WorkspaceSearchSnapshot>,
    ) -> Result<WorkspaceDialogOutcome, WorkspaceDialogError> {
        let displayed = self
            .displayed
            .as_ref()
            .ok_or(WorkspaceDialogError::MissingProjection)?;
        let history = displayed
            .history
            .as_ref()
            .ok_or(WorkspaceDialogError::HistoryNotOffered)?;
        self.markdown
            .apply_history_event(&event, history, displayed.revision, workspace)?;
        Ok(WorkspaceDialogOutcome::Updated)
    }

    fn select_filename(
        &mut self,
        owner: &mut WorkspaceAppOwner,
        path: Option<std::path::PathBuf>,
    ) -> Result<WorkspaceDialogOutcome, WorkspaceDialogError> {
        let Some(path) = path else {
            return Ok(WorkspaceDialogOutcome::MissingFilename);
        };
        let operation = owner.select_document(&path, SelectionIntent::Foreground)?;
        self.invalidate_display();
        Ok(WorkspaceDialogOutcome::Selection(operation))
    }

    fn invalidate_display(&mut self) {
        if let Some(displayed) = self.displayed.as_mut() {
            displayed.open = false;
        }
    }
}
