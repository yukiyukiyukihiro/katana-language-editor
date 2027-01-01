use crate::workspace_navigation_coordinator::WorkspaceNavigationCoordinator;
use crate::{
    AppGroupStore, CallerOwnedDocuments, DocumentOpenContext, GroupDocumentOpenContext,
    GroupLifecycleSave, TextAccessPolicy, TextTabGroups, WorkspaceSaveInput,
};
use std::rc::Rc;

mod binding;
mod bootstrap;
mod close;
mod close_request;
mod diagnostic_report;
mod diagnostic_sources;
pub(crate) mod document_search;
mod filename_selection;
mod inline_rename_request;
mod markdown_selection;
mod operations;
mod pending_tab_action;
mod pin;
mod popup_action_selection;
pub(crate) mod projection;
mod search_dialog;
mod search_workspace;
pub use search_workspace::WorkspaceScanSetupError;
mod tab_model;
mod tab_order;
mod view;

pub use projection::{
    WorkspaceDialogLog, WorkspaceEffectLog, WorkspaceEffectOutcome, WorkspaceLeaseProvider,
    WorkspaceProjectionError, WorkspaceRejection, WorkspaceTabLog, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};

pub(crate) use binding::BindingClock;
pub use binding::{WorkspaceBindingStamp, WorkspaceOwnerFault};
pub use close::{
    WorkspaceBulkClose, WorkspaceCloseOutcome, WorkspaceCloseReport, WorkspaceOwnerUnavailable,
};
pub use close_request::{WorkspaceCloseRequest, WorkspaceCloseRequestError};
pub use diagnostic_report::{WorkspaceDiagnosticError, WorkspaceDiagnosticReport};
pub use diagnostic_sources::WorkspaceDiagnosticSource;
pub use filename_selection::{WorkspaceFilenameSelectionError, WorkspaceFilenameSelectionResult};
pub use operations::WorkspaceOperation;
pub use pin::WorkspacePinReport;
pub use popup_action_selection::{
    GroupPopupActionSelection, GroupPopupActionSelectionError, GroupPopupApplyError,
    GroupPopupApplyResult,
};
pub use search_dialog::{
    WorkspaceDialogError, WorkspaceDialogLabels, WorkspaceDialogOutcome, WorkspaceSearchDialog,
};
pub use tab_model::WorkspaceTabDragCheckpoint;
pub use tab_order::WorkspaceTabEntry;
pub use view::{
    ActiveDocumentView, WorkspaceDocumentView, WorkspaceOwnerView, WorkspaceSearchView,
};

/// 復元済みの実coordinatorと、完全なcaller所有設定を移譲する。
pub struct WorkspaceOwnerContext {
    pub groups: TextTabGroups,
    pub store: AppGroupStore,
    pub documents: CallerOwnedDocuments,
    pub workspace: WorkspaceSaveInput,
    pub settings_save_error: Option<String>,
    pub policy: TextAccessPolicy,
}

pub struct WorkspaceAppOwner {
    coordinator: WorkspaceNavigationCoordinator,
    context: WorkspaceOwnerContext,
    domain: Rc<()>,
    pending_close_confirm: Option<WorkspaceCloseRequest>,
    pending_inline_rename_group: Option<String>,
    inline_rename_request_generation: uuid::Uuid,
    pending_tab_action: pending_tab_action::PendingTabActionSlot,
    projection: projection::WorkspaceProjectionState,
    document_search: document_search::DocumentSearchSession,
    markdown_jump_binding: Option<WorkspaceBindingStamp>,
    diagnostics: diagnostic_report::DiagnosticCache,
    search_binding: Option<WorkspaceBindingStamp>,
    tab_model_generation: uuid::Uuid,
    group_model_generation: uuid::Uuid,
    last_accepted_tab_drag_cut: Option<uuid::Uuid>,
}

impl WorkspaceAppOwner {
    pub fn pending_close_request(&self) -> Option<WorkspaceCloseRequest> {
        self.pending_close_confirm
    }

    pub(super) fn pending_close_slot(&self) -> Option<usize> {
        let record = self.pending_close_confirm?.record_identity();
        (0..self.coordinator.open_count()).find(|&slot| {
            self.coordinator
                .registry_for_owner()
                .owner_tab_record(slot)
                .is_some_and(|(identity, _, _)| identity == record)
        })
    }
}

impl WorkspaceAppOwner {
    pub fn new(
        mut coordinator: WorkspaceNavigationCoordinator,
        context: WorkspaceOwnerContext,
    ) -> Self {
        coordinator.seed_owner_binding();
        Self {
            coordinator,
            context,
            domain: Rc::new(()),
            pending_close_confirm: None,
            pending_inline_rename_group: None,
            inline_rename_request_generation: uuid::Uuid::new_v4(),
            pending_tab_action: pending_tab_action::PendingTabActionSlot::default(),
            projection: projection::WorkspaceProjectionState::default(),
            document_search: document_search::DocumentSearchSession::default(),
            markdown_jump_binding: None,
            diagnostics: diagnostic_report::DiagnosticCache::default(),
            search_binding: None,
            tab_model_generation: uuid::Uuid::new_v4(),
            group_model_generation: uuid::Uuid::new_v4(),
            last_accepted_tab_drag_cut: None,
        }
    }
}

impl WorkspaceOwnerContext {
    fn selection(&mut self) -> DocumentOpenContext<'_> {
        DocumentOpenContext {
            groups: &self.groups,
            store: &self.store,
            documents: &mut self.documents,
            workspace: &mut self.workspace,
            settings_save_error: &mut self.settings_save_error,
            policy: self.policy,
        }
    }

    fn group_open(&mut self) -> GroupDocumentOpenContext<'_> {
        GroupDocumentOpenContext {
            groups: &mut self.groups,
            store: &self.store,
            documents: &mut self.documents,
            workspace: &mut self.workspace,
            settings_save_error: &mut self.settings_save_error,
            policy: self.policy,
        }
    }

    fn lifecycle(&mut self) -> GroupLifecycleSave<'_> {
        GroupLifecycleSave {
            groups: &mut self.groups,
            store: &self.store,
            documents: &mut self.documents,
            workspace: &self.workspace,
            settings_save_error: &mut self.settings_save_error,
        }
    }
}

#[cfg(test)]
mod tests;
