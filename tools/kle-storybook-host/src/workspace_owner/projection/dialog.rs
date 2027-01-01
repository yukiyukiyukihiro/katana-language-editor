use super::{WorkspaceLeaseProvider, WorkspaceProjectionError};
use crate::{
    WorkspaceAppOwner, WorkspaceDialogLabels, WorkspaceDialogOutcome, WorkspaceSearchDialog,
    WorkspaceSearchSnapshot,
};
use katana_ui_core::egui::text_command_surface::{
    SelectionDialogEvent, SelectionDialogProjectionLease,
};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};

#[derive(Clone, Default)]
pub struct WorkspaceDialogLog(Rc<Cell<VecDeque<WorkspaceDialogOutcome>>>);

impl WorkspaceDialogLog {
    pub fn drain(&self) -> Vec<WorkspaceDialogOutcome> {
        self.0.take().into_iter().collect()
    }

    fn record(&self, outcomes: Vec<WorkspaceDialogOutcome>) {
        let mut records = self.0.take();
        records.extend(outcomes);
        self.0.set(records);
    }
}

#[derive(Clone)]
pub(crate) struct WorkspaceDialogPort {
    state: Rc<RefCell<WorkspaceSearchDialog>>,
    workspace: Option<Rc<WorkspaceSearchSnapshot>>,
    outcomes: WorkspaceDialogLog,
}

impl WorkspaceLeaseProvider {
    pub fn initialize_workspace_search(self) -> Result<Self, WorkspaceProjectionError> {
        if self.dialog.is_some() {
            return Ok(self);
        }
        let snapshot = {
            let owner = self
                .owner
                .try_borrow()
                .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
            owner
                .scan_search_workspace()
                .map_err(WorkspaceProjectionError::WorkspaceScan)?
        };
        Ok(self.with_search_dialog(
            Rc::new(RefCell::new(WorkspaceSearchDialog::default())),
            snapshot.map(Rc::new),
        ))
    }

    pub fn with_search_dialog(
        mut self,
        state: Rc<RefCell<WorkspaceSearchDialog>>,
        workspace: Option<Rc<WorkspaceSearchSnapshot>>,
    ) -> Self {
        self.dialog = Some(WorkspaceDialogPort {
            state,
            workspace,
            outcomes: WorkspaceDialogLog::default(),
        });
        self
    }

    pub fn search_dialog_log(&self) -> Option<WorkspaceDialogLog> {
        self.dialog.as_ref().map(|dialog| dialog.outcomes.clone())
    }

    pub fn project_search_dialog(
        &self,
        labels: &WorkspaceDialogLabels,
    ) -> Result<Option<SelectionDialogProjectionLease>, WorkspaceProjectionError> {
        let Some(dialog) = &self.dialog else {
            return Ok(None);
        };
        let owner = self
            .owner
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        let mut state = dialog
            .state
            .try_borrow_mut()
            .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
        state
            .project_if_changed(
                labels,
                dialog.workspace.as_deref(),
                owner.view().search_modal_open,
            )
            .map_err(WorkspaceProjectionError::Dialog)
    }
}

impl WorkspaceDialogPort {
    pub(super) fn validate(
        &self,
        events: &[SelectionDialogEvent],
    ) -> Result<(), WorkspaceProjectionError> {
        let state = self
            .state
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
        state
            .validate_frame(events)
            .map_err(WorkspaceProjectionError::Dialog)
    }

    pub(super) fn apply(
        &self,
        owner: &mut WorkspaceAppOwner,
        events: &[SelectionDialogEvent],
    ) -> Result<(), WorkspaceProjectionError> {
        let mut state = self
            .state
            .try_borrow_mut()
            .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
        let outcomes = state
            .apply_frame(owner, events, self.workspace.as_deref())
            .map_err(WorkspaceProjectionError::Dialog)?;
        let fault = outcomes.iter().find_map(|outcome| match outcome {
            WorkspaceDialogOutcome::Selection(operation) => operation.binding_epoch.err(),
            _ => None,
        });
        self.outcomes.record(outcomes);
        fault.map_or(Ok(()), |fault| Err(WorkspaceProjectionError::Owner(fault)))
    }
}
