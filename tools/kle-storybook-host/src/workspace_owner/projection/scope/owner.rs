use super::{
    WorkspaceAppOwner, WorkspaceEffectOutcome, WorkspaceEffectScope, WorkspaceProjectionError,
    WorkspaceRejection,
};

impl WorkspaceEffectScope {
    pub(super) fn document_options(
        owner: &WorkspaceAppOwner,
        observation: crate::effects::ObservationMode,
    ) -> crate::effects::BatchOptions {
        let settings = owner.context.documents.settings();
        let format = crate::FormatSettings::for_workspace(
            &settings,
            owner.context.workspace.root.as_deref(),
            owner.context.store.markdown_config_path(),
        );
        crate::effects::BatchOptions::for_ui_root(Some(settings), observation)
            .with_format_settings(format)
    }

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
