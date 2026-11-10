use super::{WorkspaceEffectOutcome, WorkspaceProjectionError};

pub(super) fn validate_edit_revision(
    host: &crate::FunctionalEditorHost,
    revision: u64,
) -> Result<(), WorkspaceEffectOutcome> {
    let shared = host.shared();
    let state = shared
        .try_borrow()
        .map_err(|_| WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HostBorrow))?;
    if state.snapshot().revision() != revision {
        return Err(WorkspaceEffectOutcome::Rejected(
            crate::WorkspaceRejection::OldEditRevision,
        ));
    }
    Ok(())
}
