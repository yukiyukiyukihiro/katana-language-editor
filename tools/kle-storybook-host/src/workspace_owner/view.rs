use super::{WorkspaceAppOwner, WorkspaceOwnerFault, tab_order::derive_tab_order};
use crate::{
    CallerOwnedDocuments, DocumentState, TextTabGroups, WorkspaceSaveInput, WorkspaceViewMode,
};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveDocumentView {
    Text { path: PathBuf, state: DocumentState },
    Unloaded { path: PathBuf },
    None,
    InvalidRaw { index: usize, len: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceDocumentView {
    pub path: PathBuf,
    pub pinned: bool,
    pub loaded: bool,
}

#[derive(Debug, Clone)]
pub struct WorkspaceSearchView {
    pub visible: bool,
    pub query: String,
    pub replacement: String,
    pub regex: bool,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub matches: Option<Vec<std::ops::Range<usize>>>,
    pub active_index: Option<usize>,
    pub validation_error: Option<String>,
    pub pending_scroll: Option<katana_ui_core::text_surface::TextSurfaceScrollRequest>,
}

impl WorkspaceSearchView {
    fn from_state(state: &crate::host::State) -> Option<Self> {
        let search = state.search.as_ref()?;
        Some(Self {
            visible: state.search_visible,
            query: search.query.clone(),
            replacement: search.replacement.clone(),
            regex: search.regex,
            case_sensitive: search.case_sensitive,
            whole_word: search.whole_word,
            matches: state.search_results.as_ref().map(|results| {
                results
                    .matches()
                    .iter()
                    .map(|item| item.range.clone())
                    .collect()
            }),
            active_index: state.active_match,
            validation_error: search.validation_error.clone(),
            pending_scroll: state.search_navigation.pending(),
        })
    }
}

pub struct WorkspaceOwnerView<'a> {
    pub active: ActiveDocumentView,
    pub document_error: Option<String>,
    pub search: Result<Option<WorkspaceSearchView>, crate::HostError>,
    pub raw_active_index: Option<usize>,
    pub documents: Vec<WorkspaceDocumentView>,
    pub groups: &'a TextTabGroups,
    pub tab_order: Vec<super::WorkspaceTabEntry>,
    pub settings: &'a CallerOwnedDocuments,
    pub workspace: &'a WorkspaceSaveInput,
    pub settings_save_error: Option<&'a str>,
    pub pending: Vec<PathBuf>,
    pub view_mode: WorkspaceViewMode,
    pub search_modal_open: bool,
    pub scroll_to_line: Option<usize>,
    pub binding_epoch: Result<u64, WorkspaceOwnerFault>,
    pub pending_close_confirm: Option<usize>,
    /// 原本互換の発行時番号。現在の操作対象には使わず、確認はopaque requestで行う。
    pub pending_close_raw_index: Option<usize>,
}

impl WorkspaceAppOwner {
    pub fn view(&self) -> WorkspaceOwnerView<'_> {
        let registry = self.coordinator.registry_for_owner();
        let documents = registry.owner_documents();
        let tab_order = derive_tab_order(&documents, self.context.groups.groups());
        WorkspaceOwnerView {
            active: self.active_view(),
            document_error: self
                .coordinator
                .active_host()
                .and_then(|host| host.last_effect_error()),
            search: self.active_search_view(),
            raw_active_index: registry.owner_raw_active().0,
            documents,
            groups: &self.context.groups,
            tab_order,
            settings: &self.context.documents,
            workspace: &self.context.workspace,
            settings_save_error: self.context.settings_save_error.as_deref(),
            pending: self.pending_paths(),
            view_mode: self.coordinator.active_view_mode(),
            search_modal_open: self.coordinator.search_modal_open(),
            scroll_to_line: self.coordinator.scroll_to_line(),
            binding_epoch: self.coordinator.owner_binding.epoch(),
            pending_close_confirm: self.pending_close_slot(),
            pending_close_raw_index: self
                .pending_close_confirm
                .map(|request| request.raw_index()),
        }
    }

    fn pending_paths(&self) -> Vec<PathBuf> {
        self.coordinator
            .pending_document_opens()
            .map(PathBuf::from)
            .collect()
    }

    fn active_view(&self) -> ActiveDocumentView {
        let registry = self.coordinator.registry_for_owner();
        let (raw, len) = registry.owner_raw_active();
        let Some(index) = raw else {
            return ActiveDocumentView::None;
        };
        match registry.owner_active_record() {
            Some((path, Some(host))) => ActiveDocumentView::Text {
                path: path.to_owned(),
                state: host.state(),
            },
            Some((path, None)) => ActiveDocumentView::Unloaded {
                path: path.to_owned(),
            },
            None => ActiveDocumentView::InvalidRaw { index, len },
        }
    }

    fn active_search_view(&self) -> Result<Option<WorkspaceSearchView>, crate::HostError> {
        let Some(host) = self.coordinator.active_host() else {
            return Ok(None);
        };
        let shared = host.shared();
        let state = shared
            .try_borrow()
            .map_err(|_| crate::HostError::StateBorrowConflict)?;
        let stamp = self.binding_stamp()?;
        if self
            .search_binding
            .as_ref()
            .is_some_and(|old| old.same_navigation_binding(&stamp))
        {
            return Ok(WorkspaceSearchView::from_state(&state));
        }
        let mut derived = state.clone();
        derived.search_navigation = Default::default();
        self.document_search.install(&mut derived);
        if derived.search_visible {
            derived.refresh_search()?;
        }
        Ok(WorkspaceSearchView::from_state(&derived))
    }
}
