use super::{SessionCandidate, SessionOwner};
use crate::{HostError, workspace_owner::document_search::DocumentSearchSession};

pub(in crate::effects::transaction) enum PreparedSessionCommit<'a> {
    Standalone,
    Workspace {
        current: &'a mut DocumentSearchSession,
        staged: DocumentSearchSession,
    },
}

impl<'a> PreparedSessionCommit<'a> {
    pub(in crate::effects::transaction) fn validate(
        owner: SessionOwner<'a>,
        candidate: SessionCandidate,
    ) -> Result<Self, HostError> {
        match (owner, candidate) {
            (SessionOwner::Standalone, SessionCandidate::Standalone) => Ok(Self::Standalone),
            (
                SessionOwner::Workspace(current),
                SessionCandidate::Workspace {
                    expected_before,
                    staged,
                },
            ) if *current == expected_before => Ok(Self::Workspace { current, staged }),
            _ => Err(HostError::SearchSessionMismatch),
        }
    }

    pub(in crate::effects::transaction) fn commit(self) {
        if let Self::Workspace { current, staged } = self {
            *current = staged;
        }
    }
}
