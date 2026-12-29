use super::{
    GlobalOperationRequest, KucOpaqueHostEffectBatch, WorkspaceEffectScope,
    WorkspaceGlobalOperation, WorkspaceLeaseProvider, WorkspaceProjectionError,
};
use crate::{FunctionalEditorHost, WorkspaceAppOwner};

pub(super) struct CapturedOperation {
    scope: WorkspaceEffectScope,
    revision: u64,
    request: GlobalOperationRequest,
}

impl CapturedOperation {
    pub(super) fn capture(
        provider: &WorkspaceLeaseProvider,
        owner: &WorkspaceAppOwner,
        operation: WorkspaceGlobalOperation,
    ) -> Result<Option<Self>, WorkspaceProjectionError> {
        let registry = owner.coordinator.registry_for_owner();
        if registry.owner_raw_active().0.is_none() {
            return Ok(None);
        }
        let (path, host) = registry
            .owner_active_record()
            .ok_or(WorkspaceProjectionError::MissingActiveHost)?;
        let Some(request) = GlobalOperationRequest::for_document(operation, path) else {
            return Ok(None);
        };
        let revision = edit_revision(host.ok_or(WorkspaceProjectionError::MissingActiveHost)?)?;
        let stamp = owner.binding_stamp()?;
        Ok(Some(Self {
            scope: provider.effect_scope(owner, &stamp, owner.projection.revision),
            revision,
            request,
        }))
    }

    pub(super) fn into_effect(self) -> KucOpaqueHostEffectBatch {
        KucOpaqueHostEffectBatch::from_handler(move || {
            self.scope.consume_global(self.revision, self.request)
        })
    }
}

fn edit_revision(host: &FunctionalEditorHost) -> Result<u64, WorkspaceProjectionError> {
    let shared = host.shared();
    let state = shared
        .try_borrow()
        .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
    Ok(state.snapshot.revision())
}
