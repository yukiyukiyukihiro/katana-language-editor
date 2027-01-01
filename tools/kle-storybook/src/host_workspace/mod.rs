mod adapter;
mod demo_documents;
mod demo_seed;
pub(crate) mod diagnostics;
mod error;
mod reports;
mod search_dialog;
pub(crate) use reports::WorkspacePollReport;

pub(crate) use error::{WorkspaceStartupError, WorkspaceUpdateError};
use kle_storybook_host::{
    WorkspaceAppOwner, WorkspaceDialogLog, WorkspaceEffectLog, WorkspaceLeaseProvider,
    WorkspaceReportLog,
};
use std::{cell::RefCell, rc::Rc};

pub(crate) struct WorkspaceLifecycle {
    pub(crate) owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub(crate) reports: reports::WorkspaceReports,
    pub(crate) effects: WorkspaceEffectLog,
    tabs: WorkspaceReportLog,
    provider: WorkspaceLeaseProvider,
    dialogs: Option<WorkspaceDialogLog>,
    startup_report: Option<kle_storybook_host::WorkspaceBootstrapReport>,
}

impl WorkspaceLifecycle {
    #[cfg(test)]
    pub(crate) fn for_test_owner(
        owner: Rc<RefCell<WorkspaceAppOwner>>,
    ) -> Result<Self, WorkspaceStartupError> {
        let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
        let effects = provider
            .effect_log()
            .map_err(WorkspaceStartupError::Projection)?;
        let tabs = provider
            .workspace_report_log()
            .map_err(WorkspaceStartupError::Projection)?;
        Ok(Self {
            owner,
            reports: reports::WorkspaceReports::new(),
            effects,
            tabs,
            provider,
            dialogs: None,
            startup_report: None,
        })
    }

    pub(crate) fn demo(directory: &std::path::Path) -> Result<Self, WorkspaceStartupError> {
        adapter::demo(directory)
    }

    pub(crate) fn from_bootstrap(
        bootstrap: kle_storybook_host::WorkspaceBootstrap,
    ) -> Result<Self, WorkspaceStartupError> {
        let owner = Rc::new(RefCell::new(bootstrap.owner));
        let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
        let effects = provider
            .effect_log()
            .map_err(WorkspaceStartupError::Projection)?;
        let tabs = provider
            .workspace_report_log()
            .map_err(WorkspaceStartupError::Projection)?;
        Ok(Self {
            owner,
            reports: reports::WorkspaceReports::new(),
            startup_report: Some(bootstrap.report),
            effects,
            tabs,
            provider,
            dialogs: None,
        })
    }

    pub(crate) fn provider(&self) -> WorkspaceLeaseProvider {
        self.provider.clone()
    }

    pub(crate) fn poll_claimed_frame(
        &mut self,
        context: &egui::Context,
    ) -> (
        Option<WorkspacePollReport>,
        Result<(), WorkspaceUpdateError>,
    ) {
        let operation = match self.owner.try_borrow_mut() {
            Ok(mut owner) => owner.poll_pending_document_open(),
            Err(_) => return (None, Err(WorkspaceUpdateError::OwnerBorrow)),
        };
        let fault = reports::fault(&operation);
        let repaint = operation
            .as_ref()
            .is_ok_and(|op| op.outcome.popped.is_some());
        let report = self
            .reports
            .observe(context.cumulative_frame_nr(), operation, repaint);
        if repaint {
            context.request_repaint();
        }
        (
            report,
            fault.map_or(Ok(()), |fault| Err(WorkspaceUpdateError::Owner(fault))),
        )
    }

    pub(crate) fn constructor_records(&mut self) -> Vec<diagnostics::DiagnosticRecord> {
        let mut records: Vec<_> = self
            .startup_report
            .take()
            .into_iter()
            .map(diagnostics::DiagnosticRecord::Bootstrap)
            .collect();
        records.extend(self.effect_records(0));
        records
    }

    pub(crate) fn advance_ui_pass(
        &self,
        context: &egui::Context,
    ) -> (
        Vec<diagnostics::DiagnosticRecord>,
        Result<(), WorkspaceUpdateError>,
    ) {
        let result = self.provider().advance_workspace_update();
        if matches!(result, Ok(true)) {
            context.request_repaint();
        }
        (
            self.effect_records(context.cumulative_frame_nr()),
            result.map(|_| ()).map_err(WorkspaceUpdateError::Projection),
        )
    }

    pub(crate) fn effect_records(&self, frame: u64) -> Vec<diagnostics::DiagnosticRecord> {
        let mut records: Vec<_> = self
            .effects
            .drain()
            .into_iter()
            .map(|outcome| diagnostics::DiagnosticRecord::Effect { frame, outcome })
            .collect();
        records.extend(
            self.tabs
                .drain()
                .into_iter()
                .map(|receipt| diagnostics::DiagnosticRecord::TabEffect { frame, receipt }),
        );
        records.extend(self.dialog_records(frame));
        records
    }
}

#[cfg(test)]
mod tests;
