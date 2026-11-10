use super::{WorkspaceAppOwner, WorkspaceOwnerFault};
use crate::{
    DirectDocumentRestoreReport, DocumentAdmissionError, DocumentReorderReport,
    DocumentSelectionReport, GroupDocumentAddReport, GroupDocumentCreateReport,
    GroupLifecycleAction, PendingDocumentOpenReport, SelectionIntent, TextReorderError,
    WorkspaceContentHit, WorkspaceSaveReport, WorkspaceViewMode,
};
use std::path::{Path, PathBuf};

mod group_display;
mod tab_rename;

/// 操作の実結果と、操作後の構造faultを混同しない。
#[derive(Debug)]
pub struct WorkspaceOperation<T> {
    pub outcome: T,
    pub binding_epoch: Result<u64, WorkspaceOwnerFault>,
}

impl WorkspaceAppOwner {
    pub(super) fn run<T>(
        &mut self,
        operation: impl FnOnce(&mut Self) -> T,
    ) -> Result<WorkspaceOperation<T>, WorkspaceOwnerFault> {
        let session = self.projection.retained_tabs.as_ref().cloned();
        let result = self.run_bound(operation);
        if let Some(session) = session {
            if result
                .as_ref()
                .is_ok_and(|operation| operation.binding_epoch.is_ok())
            {
                session.reconcile_after_operation(self);
            } else {
                session.invalidate();
            }
        }
        result
    }

    fn run_bound<T>(
        &mut self,
        operation: impl FnOnce(&mut Self) -> T,
    ) -> Result<WorkspaceOperation<T>, WorkspaceOwnerFault> {
        self.coordinator.owner_binding.epoch()?;
        let before = self.tab_mutation_key();
        let outcome = operation(self);
        self.observe_tab_model_change(&before);
        self.coordinator.observe_owner_binding();
        Ok(WorkspaceOperation {
            outcome,
            binding_epoch: self.coordinator.owner_binding.epoch(),
        })
    }

    pub fn select_document(
        &mut self,
        path: &Path,
        intent: SelectionIntent,
    ) -> Result<WorkspaceOperation<DocumentSelectionReport>, WorkspaceOwnerFault> {
        self.run(|owner| {
            let report = owner
                .coordinator
                .select_document(path, intent, owner.context.selection());
            if intent == SelectionIntent::Foreground {
                owner.coordinator.set_search_modal_open(false);
            }
            report
        })
    }

    pub fn select_markdown_hit(
        &mut self,
        hit: &WorkspaceContentHit,
    ) -> Result<WorkspaceOperation<DocumentSelectionReport>, WorkspaceOwnerFault> {
        self.select_document_and_jump(&hit.path, hit.line_index)
    }

    pub fn add_group_and_open(
        &mut self,
        id: &str,
        members: Vec<PathBuf>,
    ) -> Result<WorkspaceOperation<GroupDocumentAddReport>, WorkspaceOwnerFault> {
        self.run(|owner| {
            owner
                .coordinator
                .add_group_and_open(id, members, owner.context.group_open())
        })
    }

    pub fn create_group_and_open(
        &mut self,
        name: String,
        color_hex: String,
        members: Vec<PathBuf>,
    ) -> Result<WorkspaceOperation<GroupDocumentCreateReport>, WorkspaceOwnerFault> {
        self.run(|owner| {
            let report = owner.coordinator.create_group_and_open(
                name,
                color_hex,
                members,
                owner.context.group_open(),
            );
            owner.request_inline_rename_group(report.group_id.clone());
            report
        })
    }

    pub fn poll_pending_document_open(
        &mut self,
    ) -> Result<WorkspaceOperation<PendingDocumentOpenReport>, WorkspaceOwnerFault> {
        self.run(|owner| {
            owner
                .coordinator
                .poll_pending_document_open(owner.context.group_open())
        })
    }

    pub fn restore_closed_document(
        &mut self,
    ) -> Result<WorkspaceOperation<Option<DirectDocumentRestoreReport>>, WorkspaceOwnerFault> {
        self.run(|owner| {
            owner
                .coordinator
                .restore_closed_document(owner.context.group_open())
        })
    }

    pub fn apply_document_reorder(
        &mut self,
        from: usize,
        to: usize,
        group: Option<Option<String>>,
    ) -> Result<
        WorkspaceOperation<Result<DocumentReorderReport, TextReorderError>>,
        WorkspaceOwnerFault,
    > {
        self.run(|owner| {
            owner
                .coordinator
                .apply_document_reorder(from, to, group, owner.context.lifecycle())
        })
    }

    pub fn apply_group_lifecycle(
        &mut self,
        action: GroupLifecycleAction,
    ) -> Result<
        WorkspaceOperation<Result<WorkspaceSaveReport, DocumentAdmissionError>>,
        WorkspaceOwnerFault,
    > {
        let carry = group_display::capture(self, &action);
        self.projection.invalidate_retained_tabs();
        let result = self.run(|owner| {
            owner
                .coordinator
                .apply_group_lifecycle(action.clone(), owner.context.lifecycle())
        });
        group_display::finish(self, &action, carry, &result);
        result
    }

    pub fn set_active_view_mode(
        &mut self,
        mode: WorkspaceViewMode,
    ) -> Result<WorkspaceOperation<()>, WorkspaceOwnerFault> {
        self.run(|owner| owner.coordinator.set_active_view_mode(mode))
    }

    pub fn set_search_modal_open(
        &mut self,
        open: bool,
    ) -> Result<WorkspaceOperation<()>, WorkspaceOwnerFault> {
        self.run(|owner| owner.coordinator.set_search_modal_open(open))
    }
}
