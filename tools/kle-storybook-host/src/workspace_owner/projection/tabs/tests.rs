use super::{TabCatalog, WorkspaceTabPort};
use crate::{WorkspaceAppOwner, WorkspaceTabOutcome, WorkspaceTabRejection};
use katana_ui_core::egui::text_command_surface::{
    TabStripProposal, TabStripProposalOperation, TabStripProposalPortHandle,
};
use std::{cell::RefCell, error::Error, path::PathBuf, rc::Rc};

mod arbitration;
mod assertions;
mod bulk_close_queue;
mod close_queue;
mod collapse;
mod confirm_admission;
mod create_group;
mod creation_queue;
mod fixture;
mod group_operations;
mod identity_guards;
mod inline_request;
mod membership;
mod membership_queue;
mod navigation;
mod pin_lifetime;
mod pin_queue;
mod proposals;
mod queued_popup;
mod rejections;
mod rename;
mod restore_queue;
mod root;
mod root_membership;
mod root_navigation;
mod selection_queue;
#[path = "tests/target_occurrences.rs"]
mod target_occurrences;
mod unoffered_operations;
mod virtual_paths;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

struct Case {
    owner: Rc<RefCell<WorkspaceAppOwner>>,
    handle: TabStripProposalPortHandle,
    correlation: katana_ui_core::egui::text_command_surface::TabStripCorrelation,
    tabs: Vec<katana_ui_core::egui::text_command_surface::TabStripTabTarget>,
    groups: Vec<katana_ui_core::egui::text_command_surface::TabStripGroupTarget>,
    colors: Vec<katana_ui_core::egui::text_command_surface::TabStripSwatchTarget>,
    files: Vec<PathBuf>,
    _directory: tempfile::TempDir,
    log: crate::WorkspaceTabLog,
}

struct Snapshot {
    active: crate::ActiveDocumentView,
    raw_active: Option<usize>,
    documents: Vec<crate::WorkspaceDocumentView>,
    projection_revision: u64,
    groups: Vec<crate::TextTabGroup>,
    pending_close_confirm: Option<usize>,
    pending_close_raw_index: Option<usize>,
    pending_close_request: Option<crate::WorkspaceCloseRequest>,
    pending_inline_rename_group: Option<String>,
    pending_popup_action: Option<crate::GroupLifecycleAction>,
    pending_tab_selection: Option<PathBuf>,
    pending_tab_pin: Option<usize>,
    pending_tab_pin_identity: Option<uuid::Uuid>,
    pending_tab_close_identity: Option<uuid::Uuid>,
    pending_tab_bulk_close: Option<(crate::WorkspaceBulkClose, Option<uuid::Uuid>)>,
    pending_tab_restore: bool,
    pending_tab_group_creation: Option<PathBuf>,
    pending_tab_group_add: Option<(String, PathBuf)>,
    pending_tab_group_removal: Option<PathBuf>,
    recently_closed: Vec<(PathBuf, bool)>,
    search_modal_open: bool,
    binding_epoch: Result<u64, crate::WorkspaceOwnerFault>,
    files: Vec<(PathBuf, Option<Vec<u8>>)>,
    settings_save_error: Option<String>,
}

impl Case {
    fn new(active: Option<usize>, dirty: bool) -> TestResult<Self> {
        fixture::case(active, dirty)
    }

    fn forward(
        &mut self,
        nonce: u64,
        operation: TabStripProposalOperation,
    ) -> Result<(), katana_ui_core::egui::text_command_surface::TabStripProposalPortError> {
        self.handle.forward_once(TabStripProposal::new(
            nonce,
            self.correlation.clone(),
            operation,
        ))
    }

    fn snapshot(&self) -> TestResult<Snapshot> {
        assertions::snapshot(self)
    }

    fn accepted(&mut self, nonce: u64, operation: TabStripProposalOperation) -> TestResult {
        self.forward(nonce, operation)
            .map_err(|error| format!("tab proposal refused: {error:?}").into())
    }

    fn advance_workspace_update(&self) -> TestResult {
        assert!(
            crate::WorkspaceLeaseProvider::new(Rc::clone(&self.owner))
                .advance_workspace_update()?
        );
        Ok(())
    }
}
