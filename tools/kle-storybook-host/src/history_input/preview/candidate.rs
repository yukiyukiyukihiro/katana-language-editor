use crate::{
    history_input::HistoryObservationFeeder,
    host::{HostError, State},
    host_history::{HistoryOwner, HistoryTransitionError},
    search_navigation::delivery::PreparedJournalCommit,
};
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;

pub(crate) enum HistoryRestoreInput {
    Ordered(Box<PreparedHistoryCandidate>),
    Isolated {
        redo: bool,
    },
    BoundIsolated {
        redo: bool,
        observation: Box<crate::HistoryObservation>,
    },
    TerminalUndo {
        batch: crate::event_batch::EventBatch,
        observation: Box<crate::HistoryObservation>,
    },
}

impl HistoryRestoreInput {
    pub(crate) fn terminal(
        batch: crate::event_batch::EventBatch,
        observation: crate::HistoryObservation,
    ) -> Self {
        Self::TerminalUndo {
            batch,
            observation: Box::new(observation),
        }
    }

    pub(crate) fn bound_isolated(
        operation: katana_ui_core::text_surface::TextSurfaceHistoryOperation,
        observation: crate::HistoryObservation,
    ) -> Self {
        Self::BoundIsolated {
            redo: operation == katana_ui_core::text_surface::TextSurfaceHistoryOperation::Redo,
            observation: Box::new(observation),
        }
    }
}

pub(crate) struct PreparedHistoryCandidate {
    candidate: State,
    target: KucUiSelectionSnapshot,
    journal_commit: PreparedJournalCommit,
}

impl PreparedHistoryCandidate {
    pub(crate) fn seal(
        mut candidate: State,
        target: KucUiSelectionSnapshot,
        journal: crate::search_navigation::delivery::JournalFork,
    ) -> Result<Self, HostError> {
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

    pub(crate) fn prepare_restore(
        live: &State,
        input: HistoryRestoreInput,
    ) -> Result<Self, HostError> {
        live.check_history_restore()?;
        if live.history_input_document.is_some() {
            return Err(HostError::PendingHistoryInput);
        }
        match input {
            HistoryRestoreInput::Ordered(prepared) => Ok(*prepared),
            other => Self::prepare_with(live.clone(), |candidate| other.apply(live, candidate)),
        }
    }

    pub(super) fn prepare(candidate: State, redo: bool) -> Result<Self, HostError> {
        Self::prepare_with(candidate, |_| Ok(redo))
    }
}

impl HistoryRestoreInput {
    fn apply(self, live: &State, candidate: &mut State) -> Result<bool, HostError> {
        match self {
            Self::Ordered(_) => Err(HostError::InvalidHistoryObservation),
            Self::Isolated { redo } => Ok(redo),
            Self::BoundIsolated { redo, observation } => {
                Self::observe_bound_before(candidate, &observation)?;
                Ok(redo)
            }
            Self::TerminalUndo { batch, observation } => {
                if matches!(live.history, HistoryOwner::Direct(_)) {
                    return Err(HostError::UnobservedTerminalHistory);
                }
                crate::effects::HostEffectApplier::apply_history_edit(
                    candidate,
                    live,
                    batch,
                    *observation,
                )?;
                Ok(false)
            }
        }
    }

    fn observe_bound_before(
        candidate: &mut State,
        observation: &crate::HistoryObservation,
    ) -> Result<(), HostError> {
        if !matches!(&candidate.history, HistoryOwner::Observed(_)) {
            return Ok(());
        }
        let before = observation.isolated_before()?;
        HistoryObservationFeeder::feed(
            candidate,
            observation.time,
            observation.binding,
            before,
            None,
        )
    }
}

impl PreparedHistoryCandidate {
    fn prepare_with(
        mut candidate: State,
        apply_input: impl FnOnce(&mut State) -> Result<bool, HostError>,
    ) -> Result<Self, HostError> {
        /* WHY: 候補の検索更新で配送記録を実sourceと共有しない。 */
        let journal = candidate.search_navigation.fork_journal();
        let redo = apply_input(&mut candidate)?;
        let target = Self::candidate_target(&mut candidate, redo)?;
        candidate.refresh_search()?;
        Self::seal(candidate, target, journal)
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
