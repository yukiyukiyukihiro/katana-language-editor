use crate::{host::State, workspace_owner::document_search::DocumentSearchSession};

pub(in crate::effects::transaction) enum SessionCandidate {
    Standalone,
    Workspace {
        expected_before: DocumentSearchSession,
        staged: DocumentSearchSession,
    },
}

impl SessionCandidate {
    pub(in crate::effects::transaction) fn workspace(
        expected_before: DocumentSearchSession,
    ) -> Self {
        Self::Workspace {
            staged: expected_before.clone(),
            expected_before,
        }
    }

    pub(in crate::effects::transaction) fn install(&self, state: &mut State) {
        if let Self::Workspace { staged, .. } = self {
            staged.install(state);
        }
    }

    pub(in crate::effects::transaction) fn capture(&mut self, state: &State) {
        if let Self::Workspace { staged, .. } = self {
            staged.capture(state);
        }
    }
}
