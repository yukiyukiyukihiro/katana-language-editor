use super::{EventBatch, HostEffectApplier, HostError, Rc, RefCell, ScrollBinding, State};
use crate::workspace_owner::document_search::DocumentSearchSession;

mod prepared_session_commit;
mod session_candidate;
pub(in crate::effects::transaction) use prepared_session_commit::PreparedSessionCommit;
pub(in crate::effects::transaction) use session_candidate::SessionCandidate;

#[cfg(test)]
#[path = "workspace_tests.rs"]
mod tests;

pub(in crate::effects::transaction) enum SessionOwner<'a> {
    Standalone,
    Workspace(&'a mut DocumentSearchSession),
}

impl<'a> SessionOwner<'a> {
    pub(in crate::effects::transaction) fn workspace(
        current: &'a mut DocumentSearchSession,
    ) -> Self {
        Self::Workspace(current)
    }

    pub(in crate::effects::transaction) fn candidate(&self) -> SessionCandidate {
        match self {
            Self::Standalone => SessionCandidate::Standalone,
            Self::Workspace(current) => SessionCandidate::workspace((**current).clone()),
        }
    }

    pub(in crate::effects::transaction) fn prepare_commit(
        self,
        candidate: SessionCandidate,
    ) -> Result<PreparedSessionCommit<'a>, HostError> {
        PreparedSessionCommit::validate(self, candidate)
    }
}

impl HostEffectApplier {
    #[cfg(test)]
    pub(crate) fn apply_workspace_batch(
        state: &Rc<RefCell<State>>,
        expected: u64,
        expected_projection: u64,
        batch: EventBatch,
        binding: Option<ScrollBinding>,
        image_settings: Option<serde_json::Value>,
        session: &mut DocumentSearchSession,
    ) -> Result<(), HostError> {
        Self::apply_common_batch(
            state,
            expected,
            expected_projection,
            batch,
            binding,
            super::BatchOptions::new(image_settings, None),
            SessionOwner::workspace(session),
        )
    }

    pub(crate) fn apply_workspace_batch_with_options(
        state: &Rc<RefCell<State>>,
        expected: u64,
        expected_projection: u64,
        batch: EventBatch,
        binding: Option<ScrollBinding>,
        session: &mut DocumentSearchSession,
        options: super::BatchOptions,
    ) -> Result<(), HostError> {
        Self::apply_common_batch(
            state,
            expected,
            expected_projection,
            batch,
            binding,
            options,
            SessionOwner::workspace(session),
        )
    }
}
