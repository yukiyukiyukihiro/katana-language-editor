use super::{
    WorkspaceAppOwner, WorkspaceEffectOutcome, WorkspaceEffectScope, WorkspaceProjectionError,
    WorkspaceRejection,
};

impl WorkspaceEffectScope {
    pub(super) fn with_owner(
        &self,
        apply: impl FnOnce(&mut WorkspaceAppOwner) -> WorkspaceEffectOutcome,
    ) -> WorkspaceEffectOutcome {
        let Some(owner_ref) = self.owner.upgrade() else {
            return WorkspaceEffectOutcome::Rejected(WorkspaceRejection::OwnerDropped);
        };
        let mut owner = match owner_ref.try_borrow_mut() {
            Ok(owner) => owner,
            Err(_) => return WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::OwnerBorrow),
        };
        apply(&mut owner)
    }
}
