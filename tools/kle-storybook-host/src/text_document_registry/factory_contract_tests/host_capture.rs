use super::fixture::PENDING_TEXT;
use crate::text_document_registry::tests::TestResult;
use crate::{DocumentState, FunctionalEditorHost, clipboard::ClipboardState, host::State};
use katana_language_editor::editing::ByteSelection;
use std::rc::Rc;

const NO_HISTORY: usize = 0;
type HistoryPoint = (String, ByteSelection, u64);

pub(super) struct Loaded {
    host: FunctionalEditorHost,
    document: DocumentState,
    state: State,
    notice: Option<String>,
    pending: String,
}

impl Loaded {
    pub(super) fn new(host: &FunctionalEditorHost) -> TestResult<Self> {
        let state = host.shared().borrow().clone();
        let pending = pending_text(&state.clipboard)?;
        assert_eq!(pending, PENDING_TEXT);
        assert!(host.last_effect_error().is_some());
        Ok(Self {
            host: host.clone(),
            document: host.state(),
            state,
            notice: host.last_effect_error(),
            pending,
        })
    }

    pub(super) fn unchanged(&self, host: &FunctionalEditorHost) -> TestResult {
        assert!(Rc::ptr_eq(&self.host.shared(), &host.shared()));
        assert!(Rc::ptr_eq(
            &self.host.effect_error_slot(),
            &host.effect_error_slot()
        ));
        assert_eq!(host.state(), self.document);
        assert_eq!(host.last_effect_error(), self.notice);
        let shared = host.shared();
        let state = shared.borrow();
        assert!(state.clipboard.shares_backend_with(&self.state.clipboard));
        assert_eq!(pending_text(&state.clipboard)?, self.pending);
        assert_eq!(history_trace(&state)?, history_trace(&self.state)?);
        self.state_fields(&state);
        Ok(())
    }

    fn state_fields(&self, state: &State) {
        assert_eq!(state.saved_revision, self.state.saved_revision);
        assert_eq!(
            state.pending_save_revision,
            self.state.pending_save_revision
        );
        assert_eq!(
            state.latest_projection_revision,
            self.state.latest_projection_revision
        );
        assert_eq!(state.search, self.state.search);
        assert_eq!(state.search_visible, self.state.search_visible);
        assert_eq!(state.search_results, self.state.search_results);
        assert_eq!(state.active_match, self.state.active_match);
        assert_eq!(
            state.search_navigation.pending(),
            self.state.search_navigation.pending()
        );
        assert_eq!(state.storage.text(), self.state.storage.text());
        assert_eq!(state.storage.can_save(), self.state.storage.can_save());
        assert_eq!(
            state.storage.has_pending_save(),
            self.state.storage.has_pending_save()
        );
        assert_eq!(
            state.storage.is_markdown_file(),
            self.state.storage.is_markdown_file()
        );
    }
}

fn pending_text(clipboard: &ClipboardState) -> TestResult<String> {
    /* WHY: pending無しのSystem readはOSへ進むため、既存pendingを確認してからcloneだけを読む。 */
    if !clipboard.has_pending_write() {
        return Err("prepared clipboard pending was lost".into());
    }
    assert!(clipboard.backend_is_uninitialized());
    let mut cloned = clipboard.clone();
    let pending = cloned.read_text()?;
    assert!(cloned.backend_is_uninitialized());
    Ok(pending)
}

fn history_trace(state: &State) -> TestResult<Vec<HistoryPoint>> {
    /* WHY: 実hostの履歴を動かさず、cloneのundo/redo結果も比較して件数だけの検査を避ける。 */
    let mut cloned = state.clone();
    let mut trace = vec![history_point(&cloned)];
    if cloned.history.undo_len() > NO_HISTORY {
        cloned.undo()?;
        trace.push(history_point(&cloned));
        cloned.redo()?;
        trace.push(history_point(&cloned));
    }
    if cloned.history.redo_len() > NO_HISTORY {
        cloned.redo()?;
        trace.push(history_point(&cloned));
    }
    Ok(trace)
}

fn history_point(state: &State) -> HistoryPoint {
    (
        state.snapshot.text().to_owned(),
        state.snapshot.selection(),
        state.snapshot.revision(),
    )
}
