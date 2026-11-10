use super::{
    EguiTextCommandSurfaceHostProjectionLease, WorkspaceAppOwner, WorkspaceEffectScope,
    WorkspaceLeaseProvider, WorkspaceProjectionError, empty, tabs,
};
use crate::projection::LeaseFactory;
use std::rc::Rc;

impl WorkspaceLeaseProvider {
    pub(super) fn issue(
        &self,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, WorkspaceProjectionError> {
        let staging = self.staging.capture()?;
        let mut owner = self
            .owner
            .try_borrow_mut()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        let catalog = tabs::WorkspaceTabPort::prepare(&owner)?;
        let (stamp, revision) = Self::prepare_document_projection(&mut owner)?;
        let scope = self
            .effect_scope(&owner, &stamp, revision)
            .with_staging(staging);
        let lease = Self::document_lease(&owner, revision, scope)?;
        let tabs = tabs::RetainedTabSession::prepare(
            &self.owner,
            &mut owner,
            self.tab_root,
            stamp,
            revision,
            catalog,
        )?;
        tabs.with_activity(Rc::clone(&self.activity))
            .compose(lease, revision, false)
    }

    fn document_lease(
        owner: &WorkspaceAppOwner,
        revision: u64,
        scope: WorkspaceEffectScope,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, WorkspaceProjectionError> {
        if owner.coordinator.active_host().is_some() {
            scope.prepare_current(owner)?;
        }
        match owner.coordinator.active_host() {
            Some(host) => LeaseFactory::new(host)
                .issue_scoped(revision, Some(scope))
                .map_err(WorkspaceProjectionError::Host),
            None => empty::issue(revision, scope),
        }
    }
}
