use super::{
    WorkspaceEffectOutcome, WorkspaceEffectScope, WorkspaceProjectionError, WorkspaceRejection,
};
use crate::HostError;

impl WorkspaceEffectScope {
    pub(super) fn classify(result: Result<(), HostError>) -> WorkspaceEffectOutcome {
        match result {
            Ok(()) => WorkspaceEffectOutcome::Applied,
            Err(HostError::StateBorrowConflict) => {
                WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HostBorrow)
            }
            Err(HostError::StaleRevision { .. }) => {
                WorkspaceEffectOutcome::Rejected(WorkspaceRejection::OldEditRevision)
            }
            Err(HostError::StaleProjection) => {
                WorkspaceEffectOutcome::Rejected(WorkspaceRejection::OldProjection)
            }
            Err(
                HostError::Editing(katana_language_editor::editing::EditingError::ReadOnly)
                | HostError::Search(katana_language_editor::search::SearchError::Editing(
                    katana_language_editor::editing::EditingError::ReadOnly,
                )),
            ) => WorkspaceEffectOutcome::Rejected(WorkspaceRejection::ReadOnly),
            Err(
                error @ (HostError::Storage(_)
                | HostError::Clipboard(_)
                | HostError::ImageAsset(_)
                | HostError::MixedExternalWrites
                | HostError::MixedEditAndHistory),
            ) => WorkspaceEffectOutcome::OperationRejected(error),
            Err(error) => WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::Host(error)),
        }
    }
}
