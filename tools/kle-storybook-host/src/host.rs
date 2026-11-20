pub use crate::host_error::{HistoryRestoreExecutionError, HostError};
use crate::host_history::HistoryOwner;
use crate::search::SearchState;
use crate::search_navigation::SearchNavigationState;
use katana_language_editor::{
    editing::{ByteSelection, DocumentSnapshot, EditTransaction},
    markdown::{MarkdownEditor, MarkdownOperation},
    search::SearchResults,
};
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;
use std::{cell::RefCell, rc::Rc};
use uuid::Uuid;

mod preview;
mod restore;

pub const INITIAL_DOCUMENT: &str =
    "# KLE Storybook\n\n日本語⭐️を編集してください。\n\n```rust\nfn main() {}\n```\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentState {
    pub text: String,
    pub selection: ByteSelection,
    pub revision: u64,
    pub read_only: bool,
    pub dirty: bool,
    pub undo_len: usize,
    pub redo_len: usize,
}

#[derive(Clone)]
pub struct FunctionalEditorHost {
    pub(crate) document_identity: Uuid,
    state: Rc<RefCell<State>>,
    effect_error: Rc<RefCell<Option<String>>>,
    pub(crate) standalone_history: crate::history_input::standalone::Registration,
}

#[derive(Clone)]
pub(crate) struct State {
    pub(crate) snapshot: DocumentSnapshot,
    pub(crate) saved_revision: u64,
    pub(crate) pending_save_revision: Option<u64>,
    pub(crate) history: HistoryOwner,
    pub(crate) pending_history_restore: Option<KucUiSelectionSnapshot>,
    pub(crate) history_input_document: Option<crate::history_input::HistoryInputDocument>,
    pub(crate) search: Option<SearchState>,
    pub(crate) search_visible: bool,
    pub(crate) search_results: Option<SearchResults>,
    pub(crate) active_match: Option<usize>,
    pub(crate) search_navigation: SearchNavigationState,
    pub(crate) latest_projection_revision: u64,
    pub(crate) storage: crate::storage::StorageState,
    pub(crate) format_settings: Option<crate::FormatSettings>,
    pub(crate) clipboard: crate::clipboard::ClipboardState,
    pub(crate) image_ingest: crate::image_ingest::ImageIngestState,
}

impl FunctionalEditorHost {
    pub fn new() -> Result<Self, HostError> {
        Self::with_document(INITIAL_DOCUMENT, false)
    }

    pub fn with_document(text: &str, read_only: bool) -> Result<Self, HostError> {
        let snapshot = DocumentSnapshot::new(
            text,
            ByteSelection::new(text.len(), text.len()),
            1,
            read_only,
        )?;
        let mut state = State::initial(snapshot);
        state.refresh_search()?;
        Ok(Self {
            document_identity: Uuid::new_v4(),
            state: Rc::new(RefCell::new(state)),
            effect_error: Rc::new(RefCell::new(None)),
            standalone_history: crate::history_input::standalone::Registration::default(),
        })
    }

    pub fn state(&self) -> DocumentState {
        let state = self.state.borrow();
        DocumentState {
            text: state.snapshot.text().to_owned(),
            selection: state.snapshot.selection(),
            revision: state.snapshot.revision(),
            read_only: state.snapshot.is_read_only(),
            dirty: state.is_dirty(),
            undo_len: state.history.undo_len(),
            redo_len: state.history.redo_len(),
        }
    }

    pub(crate) fn shared(&self) -> Rc<RefCell<State>> {
        Rc::clone(&self.state)
    }

    pub fn last_effect_error(&self) -> Option<String> {
        self.effect_error.borrow().clone()
    }

    pub(crate) fn effect_error_slot(&self) -> Rc<RefCell<Option<String>>> {
        Rc::clone(&self.effect_error)
    }

    pub(crate) fn allocate_projection_revision(&self) -> Result<u64, HostError> {
        let mut state = self
            .state
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        state.latest_projection_revision = state
            .latest_projection_revision
            .checked_add(1)
            .ok_or(HostError::RevisionOverflow)?;
        Ok(state.latest_projection_revision)
    }
}

impl State {
    fn initial(snapshot: DocumentSnapshot) -> Self {
        let storage = crate::storage::StorageState::memory(snapshot.text());
        Self {
            saved_revision: snapshot.revision(),
            snapshot,
            pending_save_revision: None,
            history: HistoryOwner::default(),
            pending_history_restore: None,
            history_input_document: None,
            search: Some(SearchState::default()),
            search_visible: false,
            search_results: None,
            active_match: None,
            search_navigation: SearchNavigationState::default(),
            latest_projection_revision: 0,
            storage,
            format_settings: None,
            clipboard: crate::clipboard::ClipboardState::disabled(),
            image_ingest: crate::image_ingest::ImageIngestState::default(),
        }
    }

    pub(crate) fn is_dirty(&self) -> bool {
        self.snapshot.revision() != self.saved_revision
    }

    pub(crate) fn apply_operation(
        &mut self,
        operation: MarkdownOperation,
    ) -> Result<(), HostError> {
        let transaction = MarkdownEditor::transform(&self.snapshot, operation)?;
        self.apply_transaction(transaction)
    }

    pub(crate) fn apply_transaction(
        &mut self,
        transaction: EditTransaction,
    ) -> Result<(), HostError> {
        self.check_history_restore()?;
        self.snapshot = self.history.apply(&self.snapshot, transaction)?;
        self.refresh_search()
    }

    pub(crate) fn snapshot(&self) -> &DocumentSnapshot {
        &self.snapshot
    }

    pub(crate) fn move_selection(&mut self, selection: ByteSelection) -> Result<(), HostError> {
        self.check_history_restore()?;
        let result = self.snapshot.with_selection(selection)?;
        self.history.move_selection(&self.snapshot, &result);
        self.snapshot = result;
        Ok(())
    }

    pub(crate) fn check_history_restore(&self) -> Result<(), HostError> {
        if self.pending_history_restore.is_some() {
            return Err(HostError::PendingHistoryRestore);
        }
        Ok(())
    }
}
