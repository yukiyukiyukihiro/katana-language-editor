use super::InputFailure;
use kle_storybook_host::{ActiveDocumentView, WorkspaceAppOwner, WorkspaceSearchView};
use serde::Serialize;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

#[derive(Serialize, Debug, PartialEq, Eq, Clone)]
pub(super) struct ObservedSearch {
    visible: bool,
    query: String,
    replacement: String,
    regex: bool,
    case_sensitive: bool,
    whole_word: bool,
    matches: Option<Vec<std::ops::Range<usize>>>,
    active_index: Option<usize>,
    validation_error: Option<String>,
    pending_scroll: Option<katana_ui_core::text_surface::TextSurfaceScrollRequest>,
}

impl From<WorkspaceSearchView> for ObservedSearch {
    fn from(view: WorkspaceSearchView) -> Self {
        Self {
            visible: view.visible,
            query: view.query,
            replacement: view.replacement,
            regex: view.regex,
            case_sensitive: view.case_sensitive,
            whole_word: view.whole_word,
            matches: view.matches,
            active_index: view.active_index,
            validation_error: view.validation_error,
            pending_scroll: view.pending_scroll,
        }
    }
}

#[derive(Serialize, Debug, PartialEq, Eq, Clone)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum HostState {
    Text {
        path: PathBuf,
        text: String,
        selection_anchor: usize,
        selection_focus: usize,
        document_revision: u64,
        read_only: bool,
        dirty: bool,
        undo_len: usize,
        redo_len: usize,
        search: Option<Box<ObservedSearch>>,
        binding_epoch: u64,
        active_index: usize,
    },
    Unloaded {
        path: PathBuf,
        binding_epoch: u64,
        active_index: usize,
    },
    None {
        binding_epoch: u64,
    },
    InvalidRaw {
        index: usize,
        len: usize,
        binding_epoch: u64,
    },
}

#[derive(Serialize)]
pub(super) struct HostStatePair {
    pub(super) before: HostState,
    pub(super) after: HostState,
}

impl HostStatePair {
    pub(super) fn finish(
        before: HostState,
        owner: &Rc<RefCell<WorkspaceAppOwner>>,
    ) -> Result<Self, InputFailure> {
        Ok(Self {
            before,
            after: capture(owner)?,
        })
    }
}

pub(super) fn capture(owner: &Rc<RefCell<WorkspaceAppOwner>>) -> Result<HostState, InputFailure> {
    let owner = owner
        .try_borrow()
        .map_err(|_| InputFailure::Observation("workspace owner is already borrowed"))?;
    let view = owner.view();
    let search = view
        .search
        .map_err(InputFailure::SearchObservation)?
        .map(ObservedSearch::from)
        .map(Box::new);
    let binding_epoch = view.binding_epoch.map_err(InputFailure::WorkspaceBinding)?;
    let active_index = view.raw_active_index;
    capture_active(view.active, search, binding_epoch, active_index)
}

fn capture_active(
    active: ActiveDocumentView,
    search: Option<Box<ObservedSearch>>,
    binding_epoch: u64,
    active_index: Option<usize>,
) -> Result<HostState, InputFailure> {
    Ok(match active {
        ActiveDocumentView::Text { path, state } => {
            capture_text(path, state, search, binding_epoch, active_index)?
        }
        ActiveDocumentView::Unloaded { path } => HostState::Unloaded {
            path,
            binding_epoch,
            active_index: active_index.ok_or(InputFailure::Observation(
                "unloaded document has no active index",
            ))?,
        },
        ActiveDocumentView::None => HostState::None { binding_epoch },
        ActiveDocumentView::InvalidRaw { index, len } => HostState::InvalidRaw {
            index,
            len,
            binding_epoch,
        },
    })
}

fn capture_text(
    path: PathBuf,
    state: kle_storybook_host::DocumentState,
    search: Option<Box<ObservedSearch>>,
    binding_epoch: u64,
    active_index: Option<usize>,
) -> Result<HostState, InputFailure> {
    Ok(HostState::Text {
        path,
        text: state.text,
        selection_anchor: state.selection.anchor(),
        selection_focus: state.selection.focus(),
        document_revision: state.revision,
        read_only: state.read_only,
        dirty: state.dirty,
        undo_len: state.undo_len,
        redo_len: state.redo_len,
        search,
        binding_epoch,
        active_index: active_index.ok_or(InputFailure::Observation(
            "text document has no active index",
        ))?,
    })
}
