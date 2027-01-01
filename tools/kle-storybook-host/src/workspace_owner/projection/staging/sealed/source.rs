use crate::{
    HistoryBinding, WorkspaceBindingStamp, WorkspaceLeaseProvider, WorkspaceProjectionError,
};
pub(super) struct Source {
    pub(super) provider: WorkspaceLeaseProvider,
    pub(super) stamp: WorkspaceBindingStamp,
    pub(super) projection: u64,
    pub(super) active: Option<(HistoryBinding, u64)>,
}

impl Source {
    pub(super) fn capture(
        provider: WorkspaceLeaseProvider,
    ) -> Result<Self, WorkspaceProjectionError> {
        let owner = provider
            .owner
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        let stamp = owner.binding_stamp()?;
        let projection = owner.projection.revision;
        let active = Self::capture_active(&provider, &owner)?;
        drop(owner);
        Ok(Self {
            provider,
            stamp,
            projection,
            active,
        })
    }

    fn capture_active(
        provider: &WorkspaceLeaseProvider,
        owner: &crate::workspace_owner::WorkspaceAppOwner,
    ) -> Result<Option<(HistoryBinding, u64)>, WorkspaceProjectionError> {
        owner
            .coordinator
            .active_host()
            .map(|host| {
                let source = host.shared();
                let state = source
                    .try_borrow()
                    .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
                Ok((
                    provider.binding_for_owner(owner, host),
                    state.snapshot.revision(),
                ))
            })
            .transpose()
    }

    pub(super) fn validate(&self) -> Result<(), WorkspaceProjectionError> {
        let current_binding = self.provider.active_history_binding()?;
        let current = Self::capture(self.provider.clone())?;
        if self.projection != current.projection
            || !self.stamp.same_navigation_binding(&current.stamp)
            || self.active != current.active
        {
            return Err(WorkspaceProjectionError::Host(
                crate::HostError::StaleProjection,
            ));
        }
        if current_binding != self.active.map(|(binding, _)| binding) {
            return Err(WorkspaceProjectionError::Host(
                crate::HostError::HistoryDocumentChanged,
            ));
        }
        Ok(())
    }
}
