use crate::{
    host::{FunctionalEditorHost, HostError, State},
    host_history::{HistoryBinding, HistoryTransitionError},
    projection::LeaseFactory,
    search_navigation::delivery::PreparedJournalCommit,
};
use katana_language_editor::editing::DocumentSnapshot;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, KucUiSelectionSnapshot,
};
use uuid::Uuid;

/// UI復元同期専用の候補。文書確定や外部I/Oの権限を持たない。
pub struct PreparedHistoryPreview {
    document: Uuid,
    original: DocumentSnapshot,
    reserved_projection: u64,
    candidate: State,
    target: KucUiSelectionSnapshot,
}

pub(crate) struct PreparedHistoryCandidate {
    candidate: State,
    target: KucUiSelectionSnapshot,
    journal_commit: PreparedJournalCommit,
}

impl FunctionalEditorHost {
    /// 観測済み履歴から表示候補だけを準備する。通常入力driverは変更しない。
    pub fn prepare_history_preview(
        &self,
        redo: bool,
        binding: HistoryBinding,
    ) -> Result<PreparedHistoryPreview, HostError> {
        self.history_next_stable_observation_time(binding)?;
        let original = self.original_preview_snapshot()?;
        PreparedHistoryPreview::prepare(self, original, redo)
    }

    fn original_preview_snapshot(&self) -> Result<(DocumentSnapshot, State), HostError> {
        let shared = self.shared();
        let state = shared
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?;
        Ok((state.snapshot().clone(), state.clone()))
    }
}

impl PreparedHistoryPreview {
    fn prepare(
        host: &FunctionalEditorHost,
        original: (DocumentSnapshot, State),
        redo: bool,
    ) -> Result<Self, HostError> {
        let (original, candidate) = original;
        let prepared = PreparedHistoryCandidate::prepare(candidate, redo)?;
        let reserved_projection = host.allocate_projection_revision()?;
        let (candidate, target, journal_commit) = prepared.into_parts();
        drop(journal_commit);
        Ok(Self {
            document: host.history_document_id(),
            original,
            reserved_projection,
            candidate,
            target,
        })
    }

    pub fn target_snapshot(&self) -> &KucUiSelectionSnapshot {
        &self.target
    }

    /// 対話入力を流さず、同じretained rootの同期と選択復元にだけ使用する。
    pub fn issue_lease(
        &self,
        host: &FunctionalEditorHost,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        self.validate_source(host)?;
        LeaseFactory::new(host).issue_history_preview(&self.candidate, self.reserved_projection)
    }

    fn validate_source(&self, host: &FunctionalEditorHost) -> Result<(), HostError> {
        if self.document != host.history_document_id() {
            return Err(HostError::HistoryDocumentChanged);
        }
        let shared = host.shared();
        let state = shared
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?;
        Self::validate_snapshot(&self.original, state.snapshot())
    }
}

impl PreparedHistoryCandidate {
    pub(crate) fn prepare(mut candidate: State, redo: bool) -> Result<Self, HostError> {
        /* WHY: 候補の検索更新で配送記録を実sourceと共有しない。 */
        let journal = candidate.search_navigation.fork_journal();
        let target = Self::candidate_target(&mut candidate, redo)?;
        candidate.refresh_search()?;
        let journal_commit = candidate
            .search_navigation
            .prepare_journal_commit(journal)
            .map_err(|_| HostError::NavigationJournalMismatch)?;
        Ok(Self {
            candidate,
            target,
            journal_commit,
        })
    }

    pub(crate) fn target_snapshot(&self) -> &KucUiSelectionSnapshot {
        &self.target
    }

    pub(crate) fn candidate(&self) -> &State {
        &self.candidate
    }

    pub(crate) fn complete_ui_restore(&mut self) {
        self.candidate.pending_history_restore = None;
    }

    pub(crate) fn into_parts(self) -> (State, KucUiSelectionSnapshot, PreparedJournalCommit) {
        (self.candidate, self.target, self.journal_commit)
    }

    fn candidate_target(
        candidate: &mut State,
        redo: bool,
    ) -> Result<KucUiSelectionSnapshot, HostError> {
        let result = if redo {
            candidate.redo()
        } else {
            candidate.undo()
        };
        match result {
            Err(HostError::PendingHistoryRestore) => candidate
                .pending_history_restore
                .as_ref()
                .cloned()
                .ok_or(HostError::History(
                    HistoryTransitionError::MissingObservation,
                )),
            Ok(()) => Err(HostError::History(
                HistoryTransitionError::MissingObservation,
            )),
            Err(error) => Err(error),
        }
    }
}

impl PreparedHistoryPreview {
    fn validate_snapshot(
        expected: &DocumentSnapshot,
        actual: &DocumentSnapshot,
    ) -> Result<(), HostError> {
        if expected.text() != actual.text() {
            return Err(HostError::HistoryBodyChanged);
        }
        if expected.revision() != actual.revision() {
            return Err(HostError::StaleRevision {
                expected: expected.revision(),
                actual: actual.revision(),
            });
        }
        (expected == actual).then_some(()).ok_or(HostError::History(
            HistoryTransitionError::ObservedTargetMismatch,
        ))
    }
}
