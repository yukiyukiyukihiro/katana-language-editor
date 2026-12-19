use super::{WorkspaceAppOwner, WorkspaceBindingStamp};
use katana_language_editor::{HostProjectionProvider, HostProjectionProviderError};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

mod activity;
mod chrome;
mod diagnostics;
mod dialog;
mod empty;
mod history_restore;
mod issue;
mod scope;
mod staging;
pub(super) mod tabs;
mod types;
mod update;

pub use diagnostics::{
    WorkspaceDiagnosticNavigation, WorkspaceDiagnosticNavigationError, WorkspaceDiagnosticRow,
};
pub use dialog::WorkspaceDialogLog;
pub(crate) use dialog::WorkspaceDialogPort;
pub(crate) use scope::WorkspaceEffectScope;
pub use staging::{
    BoundObservedRuntime, ObservedDocumentEffectError, PendingDocumentEffect, StagedDocumentFrame,
    StagedForwardError, WorkspaceInputScope,
};
pub use tabs::{WorkspaceTabLog, WorkspaceTabOutcome, WorkspaceTabRejection};
pub use types::{
    WorkspaceEffectLog, WorkspaceEffectOutcome, WorkspaceProjectionError, WorkspaceRejection,
};

#[derive(Clone)]
pub struct WorkspaceLeaseProvider {
    owner: Rc<RefCell<WorkspaceAppOwner>>,
    dialog: Option<WorkspaceDialogPort>,
    tab_root: uuid::Uuid,
    staging: staging::Registration,
    activity: Rc<Cell<bool>>,
    preserved_notice: Rc<Cell<Option<u64>>>,
}

impl WorkspaceLeaseProvider {
    pub fn new(owner: Rc<RefCell<WorkspaceAppOwner>>) -> Self {
        Self {
            owner,
            dialog: None,
            tab_root: uuid::Uuid::new_v4(),
            staging: staging::Registration::default(),
            activity: Rc::new(Cell::new(false)),
            preserved_notice: Rc::new(Cell::new(None)),
        }
    }

    pub fn begin_staged_document_frame(
        &self,
    ) -> Result<StagedDocumentFrame, WorkspaceProjectionError> {
        self.staging.begin()
    }

    pub fn effect_log(&self) -> Result<WorkspaceEffectLog, WorkspaceProjectionError> {
        let owner = self
            .owner
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        Ok(owner.projection.outcome.clone())
    }

    pub fn tab_effect_log(&self) -> Result<WorkspaceTabLog, WorkspaceProjectionError> {
        let owner = self
            .owner
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        Ok(owner.projection.tabs.clone())
    }

    pub fn workspace_report_log(
        &self,
    ) -> Result<crate::WorkspaceReportLog, WorkspaceProjectionError> {
        self.tab_effect_log().map(crate::WorkspaceReportLog::new)
    }

    fn prepare_document_projection(
        owner: &mut WorkspaceAppOwner,
    ) -> Result<(WorkspaceBindingStamp, u64), WorkspaceProjectionError> {
        let stamp = owner.binding_stamp()?;
        owner.prepare_document_search(&stamp)?;
        let revision = owner.allocate_workspace_projection()?;
        Ok((stamp, revision))
    }

    fn effect_scope(
        &self,
        owner: &WorkspaceAppOwner,
        stamp: &WorkspaceBindingStamp,
        revision: u64,
    ) -> WorkspaceEffectScope {
        WorkspaceEffectScope::new(
            &self.owner,
            stamp.clone(),
            revision,
            owner.projection.outcome.clone(),
        )
        .with_dialog(self.dialog.clone())
        .with_activity(Rc::clone(&self.activity))
        .with_notice_protection(Rc::clone(&self.preserved_notice))
    }
}

impl HostProjectionProvider for WorkspaceLeaseProvider {
    type Lease = EguiTextCommandSurfaceHostProjectionLease;
    type Error = WorkspaceProjectionError;

    fn retain_lease(&mut self) -> Result<Self::Lease, HostProjectionProviderError<Self::Error>> {
        self.tab_root = uuid::Uuid::new_v4();
        self.issue().map_err(HostProjectionProviderError::Provider)
    }

    fn synchronize_lease(
        &mut self,
    ) -> Result<Self::Lease, HostProjectionProviderError<Self::Error>> {
        self.issue().map_err(HostProjectionProviderError::Provider)
    }
}

#[derive(Default)]
pub(super) struct WorkspaceProjectionState {
    pub(super) revision: u64,
    diagnostic_projection: Option<diagnostics::DiagnosticProjectionStamp>,
    outcome: WorkspaceEffectLog,
    tabs: WorkspaceTabLog,
    pub(super) retained_tabs: Option<Rc<tabs::RetainedTabSession>>,
}

impl WorkspaceProjectionState {
    pub(super) fn invalidate_retained_tabs(&mut self) {
        if let Some(session) = self.retained_tabs.as_ref() {
            session.invalidate();
        }
    }
}

impl WorkspaceAppOwner {
    fn bind_diagnostics(&mut self, root: uuid::Uuid, revision: u64, stamp: WorkspaceBindingStamp) {
        self.projection.diagnostic_projection = Some(diagnostics::DiagnosticProjectionStamp::new(
            root, revision, stamp,
        ));
    }

    fn allocate_workspace_projection(&mut self) -> Result<u64, WorkspaceProjectionError> {
        let host_state = self.coordinator.active_host().map(|host| host.shared());
        let mut state = host_state
            .as_ref()
            .map(|state| state.try_borrow_mut())
            .transpose()
            .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
        let latest = state
            .as_ref()
            .map_or(0, |state| state.latest_projection_revision);
        let revision = self
            .projection
            .revision
            .max(latest)
            .checked_add(1)
            .ok_or(WorkspaceProjectionError::RevisionOverflow)?;
        if let Some(state) = state.as_mut() {
            state.latest_projection_revision = revision;
        }
        self.projection.revision = revision;
        Ok(revision)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod document_search_tests;

#[cfg(test)]
mod markdown_jump_tests;
