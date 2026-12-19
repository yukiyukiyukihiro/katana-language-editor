use super::staging::Queue;
use super::{
    EguiTextCommandSurfaceHostProjectionLease, WorkspaceAppOwner, WorkspaceBindingStamp,
    WorkspaceEffectScope, WorkspaceLeaseProvider, WorkspaceProjectionError, empty, tabs,
};
use crate::projection::LeaseFactory;
use std::rc::Rc;

impl WorkspaceLeaseProvider {
    pub(super) fn issue(
        &self,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, WorkspaceProjectionError> {
        self.issue_with_queue(self.staging.capture()?, None)
    }

    pub(super) fn issue_with_queue(
        &self,
        staging: Option<Rc<Queue>>,
        sealed: Option<std::rc::Weak<Queue>>,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, WorkspaceProjectionError> {
        let mut owner = self
            .owner
            .try_borrow_mut()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        let catalog = tabs::WorkspaceTabPort::prepare(&owner)?;
        let (stamp, revision) = Self::prepare_document_projection(&mut owner)?;
        let scope = self
            .effect_scope(&owner, &stamp, revision)
            .with_staging(staging)
            .with_sealed_staging(sealed);
        let lease = Self::document_lease(&mut owner, &stamp, revision, scope)?;
        let tabs = tabs::RetainedTabSession::prepare(
            &self.owner,
            &mut owner,
            self.tab_root,
            stamp,
            revision,
            catalog,
        )?;
        let lease = tabs
            .with_activity(Rc::clone(&self.activity))
            .compose(lease, revision, false)?;
        owner.projection.diagnostic_root = Some((self.tab_root, revision));
        Ok(lease)
    }

    fn document_lease(
        owner: &mut WorkspaceAppOwner,
        stamp: &WorkspaceBindingStamp,
        revision: u64,
        scope: WorkspaceEffectScope,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, WorkspaceProjectionError> {
        if owner.coordinator.active_host().is_some() {
            scope.prepare_current(owner)?;
        }
        owner.stage_markdown_jump(stamp, revision)?;
        match owner.coordinator.active_host() {
            Some(host) => LeaseFactory::new(host)
                .issue_scoped(revision, Some(scope))
                .map_err(WorkspaceProjectionError::Host),
            None => empty::issue(revision, scope),
        }
    }
}
