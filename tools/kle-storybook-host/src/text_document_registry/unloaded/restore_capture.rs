use super::super::{
    FunctionalEditorHost, Rc, RecordContent, TestResult, TextDocumentRegistry, explicit_text,
};
use super::{Capture, Content, Slot};
use crate::{
    DocumentState, host::State, search::SearchState, search_navigation::SearchNavigationState,
};
use katana_language_editor::{
    editing::{ByteSelection, DocumentSnapshot},
    search::{SearchEngine, SearchOptions, SearchScope},
};

const RESTORE_DOCUMENT_COUNT: usize = 6;
const PINNED_FAILED_RESTORE_ROW: usize = 3;
const INITIAL_DISK_SELECTION_OFFSET: usize = 4;

type RestoreRow = (
    [usize; RESTORE_DOCUMENT_COUNT],
    [bool; RESTORE_DOCUMENT_COUNT],
    usize,
    Option<usize>,
);

const RESTORE_ROWS: [RestoreRow; 4] = [
    (
        [0, 1, 2, 3, 4, 5],
        [true, false, false, false, false, false],
        5,
        Some(5),
    ),
    (
        [0, 5, 1, 2, 3, 4],
        [true, true, false, false, false, false],
        1,
        Some(5),
    ),
    (
        [0, 5, 1, 2, 3, 4],
        [true, true, false, false, false, false],
        5,
        None,
    ),
    (
        [0, 1, 2, 3, 4, 5],
        [true, false, false, false, false, false],
        4,
        None,
    ),
];

impl Capture {
    pub(super) fn compare_restored(
        &self,
        registry: &TextDocumentRegistry,
        saved_pin: bool,
        success: bool,
    ) -> TestResult {
        assert_eq!(self.slots.len(), RESTORE_DOCUMENT_COUNT);
        let row = match (saved_pin, success) {
            (false, true) => 0,
            (true, true) => 1,
            (false, false) => 2,
            (true, false) => PINNED_FAILED_RESTORE_ROW,
        };
        let (slots, pins, active, materialized) = RESTORE_ROWS[row];
        self.compare_layout(registry, &slots, &pins, Some(active), materialized)
    }

    pub(super) fn compare_layout(
        &self,
        registry: &TextDocumentRegistry,
        slots: &[usize],
        pins: &[bool],
        active: Option<usize>,
        materialized: Option<usize>,
    ) -> TestResult {
        assert_eq!(registry.records.len(), slots.len());
        assert_eq!(pins.len(), slots.len());
        assert_eq!(registry.active, active);
        for (index, old) in slots.iter().enumerate() {
            let record = &registry.records[index];
            let saved = &self.slots[*old];
            assert_eq!(record.raw_path.as_os_str(), saved.path.as_os_str());
            assert_eq!(record.is_pinned, pins[index]);
            if materialized == Some(*old) {
                assert!(matches!(saved.content, Content::Unloaded));
                self.initial_materialized(record)?;
            } else {
                unchanged_content(saved, record)?;
            }
        }
        self.external()
    }

    fn initial_materialized(&self, record: &crate::text_document_registry::Record) -> TestResult {
        let host = explicit_text(record)?;
        for saved in &self.slots {
            match &saved.content {
                Content::Unloaded => (),
                Content::Text(before) => {
                    assert!(!Rc::ptr_eq(&host.shared(), &before.host.shared()));
                    assert!(!Rc::ptr_eq(
                        &host.effect_error_slot(),
                        &before.host.effect_error_slot()
                    ));
                }
            }
        }
        initial_text(host)
    }
}

fn unchanged_content(saved: &Slot, record: &crate::text_document_registry::Record) -> TestResult {
    match (&saved.content, &record.content) {
        (Content::Unloaded, RecordContent::Unloaded) => Ok(()),
        (Content::Text(before), RecordContent::Text(host)) => before.unchanged(host),
        (Content::Unloaded, RecordContent::Text(host)) => {
            Err(format!("implicit load: {:?}", host.state()).into())
        }
        (Content::Text(before), RecordContent::Unloaded) => {
            Err(format!("loaded host lost: {:?}", before.host.state()).into())
        }
    }
}

fn initial_text(host: &FunctionalEditorHost) -> TestResult {
    initial_document(host);
    assert_eq!(host.last_effect_error(), None);
    let shared = host.shared();
    let state = shared.borrow();
    assert_eq!(state.saved_revision, 1);
    assert_eq!(state.pending_save_revision, None);
    assert_eq!(state.latest_projection_revision, 0);
    assert_eq!(state.history.undo_len(), 0);
    assert_eq!(state.history.redo_len(), 0);
    initial_search(&state)?;
    initial_storage(&state);
    initial_navigation(&state)
}

fn initial_search(state: &State) -> TestResult {
    assert_eq!(state.search, Some(SearchState::default()));
    assert!(!state.search_visible);
    assert_eq!(state.active_match, None);
    let snapshot = DocumentSnapshot::new(
        "disk",
        ByteSelection::new(INITIAL_DISK_SELECTION_OFFSET, INITIAL_DISK_SELECTION_OFFSET),
        1,
        true,
    )?;
    let expected =
        SearchEngine::search(&snapshot, "", SearchOptions::new(SearchScope::MarkdownText))?;
    assert_eq!(state.search_results, Some(expected));
    Ok(())
}

fn initial_storage(state: &State) {
    assert_eq!(state.storage.text(), "disk");
    assert!(state.storage.can_save());
    assert!(state.storage.is_markdown_file());
    assert!(!state.storage.has_pending_save());
    assert!(!state.clipboard.has_pending_write());
}

fn initial_navigation(state: &State) -> TestResult {
    assert_eq!(state.search_navigation.pending(), None);
    let mut actual = state.search_navigation.clone();
    let mut expected = SearchNavigationState::default();
    expected.observe_content(state.snapshot().revision());
    actual.activate(&(0..0))?;
    expected.activate(&(0..0))?;
    crate::search_navigation::contract_tests::ScrollContract::assert_independent_intents(
        &actual, &expected,
    )?;
    Ok(())
}

fn initial_document(host: &FunctionalEditorHost) {
    assert_eq!(
        host.state(),
        DocumentState {
            text: "disk".into(),
            selection: ByteSelection::new(
                INITIAL_DISK_SELECTION_OFFSET,
                INITIAL_DISK_SELECTION_OFFSET
            ),
            revision: 1,
            read_only: true,
            dirty: false,
            undo_len: 0,
            redo_len: 0,
        }
    );
}
