use crate::{
    Activation, FunctionalEditorHost, HostError, TextDocumentRegistry, WorkspaceContentHit,
};
mod bootstrap;
mod document_selection;
mod owner_bridge;
pub use document_selection::{
    DocumentOpenContext, DocumentSelectionError, DocumentSelectionOutcome, DocumentSelectionReport,
    SelectionIntent, TextAccessPolicy, UnavailableDocumentEffect,
};
#[path = "workspace_navigation_coordinator/group_creation.rs"]
mod group_creation;
#[path = "workspace_navigation_coordinator/group_dispatch.rs"]
mod group_dispatch;
pub use group_creation::{GroupDocumentCreateReport, InlineRenameDelivery};
mod group_lifecycle;
pub use group_dispatch::{
    DirectDocumentRestoreReport, GroupDocumentAddReport, GroupDocumentOpenContext,
    PendingDocumentOpenReport,
};
#[path = "workspace_navigation_coordinator/group_reorder.rs"]
mod group_reorder;
pub use group_lifecycle::{GroupLifecycleAction, GroupLifecycleSave};
pub use group_reorder::{DocumentReorderDiagnostic, DocumentReorderReport};
mod admission;
mod types;
use admission::unsupported_kind;
use std::path::{Path, PathBuf};
use thiserror::Error;
pub use types::WorkspaceUnsupportedKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceViewMode {
    PreviewOnly,
    CodeOnly,
    Split,
}

#[derive(Debug, Error)]
pub enum WorkspaceOpenError {
    #[error("could not open {attempted_path}: {source}")]
    Host {
        attempted_path: PathBuf,
        #[source]
        source: HostError,
    },
    #[error("unsupported document kind {kind:?}: {path}")]
    UnsupportedDocumentKind {
        path: PathBuf,
        kind: WorkspaceUnsupportedKind,
    },
}

#[derive(Default)]
pub struct WorkspaceNavigationCoordinator {
    registry: TextDocumentRegistry,
    pub(crate) owner_binding: crate::workspace_owner::BindingClock,
    pending_document_loads: std::collections::VecDeque<PathBuf>,
    view_modes: Vec<(PathBuf, WorkspaceViewMode)>,
    search_modal_open: bool,
    scroll_to_line: Option<usize>,
}

impl WorkspaceNavigationCoordinator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_with_system_clipboard() -> Self {
        Self {
            registry: TextDocumentRegistry::new_with_system_clipboard(),
            ..Self::default()
        }
    }

    pub fn set_search_modal_open(&mut self, open: bool) {
        self.search_modal_open = open;
    }

    pub fn set_active_view_mode(&mut self, mode: WorkspaceViewMode) {
        if let Some(path) = self.active_path().map(Path::to_path_buf) {
            self.set_path_view_mode(path, mode);
        }
    }

    pub fn select_filename(
        &mut self,
        path: &Path,
        read_only: bool,
    ) -> Result<Activation, WorkspaceOpenError> {
        if !path.exists() {
            return Ok(Activation::Missing);
        }
        let result = self.activate_text(path, read_only);
        self.search_modal_open = false;
        result
    }

    pub fn select_markdown_hit(
        &mut self,
        hit: &WorkspaceContentHit,
        read_only: bool,
    ) -> Result<Activation, WorkspaceOpenError> {
        let result = self.activate_text(&hit.path, read_only);
        self.finish_markdown_jump(hit.line_index);
        result
    }

    pub fn active_host(&self) -> Option<&FunctionalEditorHost> {
        self.registry.active_host()
    }

    pub fn active_path(&self) -> Option<&Path> {
        self.registry.active_path()
    }

    pub fn open_count(&self) -> usize {
        self.registry.open_count()
    }

    pub fn paths(&self) -> impl Iterator<Item = &Path> {
        self.registry.paths()
    }

    pub fn search_modal_open(&self) -> bool {
        self.search_modal_open
    }

    pub fn active_view_mode(&self) -> WorkspaceViewMode {
        match self
            .active_path()
            .and_then(|path| self.path_view_mode(path))
        {
            Some(mode) => mode,
            None => WorkspaceViewMode::PreviewOnly,
        }
    }

    pub fn scroll_to_line(&self) -> Option<usize> {
        self.scroll_to_line
    }

    fn activate_text(
        &mut self,
        path: &Path,
        read_only: bool,
    ) -> Result<Activation, WorkspaceOpenError> {
        let old_path = self.active_path().map(Path::to_path_buf);
        if let Some(kind) = unsupported_kind(path) {
            return Err(WorkspaceOpenError::UnsupportedDocumentKind {
                path: path.to_path_buf(),
                kind,
            });
        }
        let activation = self
            .owner_registry_step(|registry| registry.activate_text(path, read_only))
            .map_err(|source| WorkspaceOpenError::Host {
                attempted_path: path.to_path_buf(),
                source,
            });
        if activation.is_ok() && old_path.as_deref() != Some(path) {
            self.scroll_to_line = None;
            if self.path_view_mode(path).is_none() {
                self.set_path_view_mode(path.to_path_buf(), WorkspaceViewMode::PreviewOnly);
            }
        }
        activation
    }

    fn path_view_mode(&self, path: &Path) -> Option<WorkspaceViewMode> {
        self.view_modes
            .iter()
            .find(|(candidate, _)| candidate == path)
            .map(|(_, mode)| *mode)
    }

    fn set_path_view_mode(&mut self, path: PathBuf, mode: WorkspaceViewMode) {
        if let Some((_, current)) = self
            .view_modes
            .iter_mut()
            .find(|(candidate, _)| *candidate == path)
        {
            *current = mode;
        } else {
            self.view_modes.push((path, mode));
        }
    }
}

#[cfg(test)]
#[path = "workspace_navigation_coordinator/text_host_factory_tests.rs"]
mod text_host_factory_tests;

#[cfg(test)]
#[path = "workspace_navigation_coordinator/tests.rs"]
mod tests;
