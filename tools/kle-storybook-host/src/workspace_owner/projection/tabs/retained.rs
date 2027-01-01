use super::{
    CatalogSemanticKey, TabCatalog, WorkspaceProjectionError, WorkspaceTabLog, WorkspaceTabPort,
};
use crate::{WorkspaceAppOwner, WorkspaceBindingStamp};
use katana_ui_core::egui::text_command_surface::{
    TabStripCorrelation, TabStripProjectionLease, TabStripProposalPortHandle,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

mod construction;
mod display_carry;
mod drag;
mod drag_catalog;
#[cfg(test)]
mod drag_tests;
mod history_restore;
mod issuance;
#[cfg(test)]
#[path = "retained/tests/queued_group_authorization.rs"]
mod queued_group_authorization;
mod relay;
mod state;
mod transport;

pub(in crate::workspace_owner) struct RetainedTabSession {
    owner: Weak<RefCell<WorkspaceAppOwner>>,
    root: uuid::Uuid,
    active: Cell<bool>,
    identity: uuid::Uuid,
    display_identity: uuid::Uuid,
    display_carry: Cell<bool>,
    stamp: WorkspaceBindingStamp,
    correlation: TabStripCorrelation,
    request_generation: Option<uuid::Uuid>,
    expected: Cell<Option<CatalogSemanticKey>>,
    port: Rc<RefCell<Option<WorkspaceTabPort>>>,
    proposals: RefCell<TabStripProposalPortHandle>,
    mailbox: Rc<RefCell<Option<katana_ui_core::egui::text_command_surface::TabStripProposal>>>,
    dispatching: Cell<bool>,
    outcomes: WorkspaceTabLog,
}

pub(in crate::workspace_owner::projection) struct PreparedTabAttachment {
    session: Rc<RetainedTabSession>,
    request: uuid::Uuid,
    issued: drag_catalog::IssuedDragCatalog,
    pub(in crate::workspace_owner::projection) activity: Option<Rc<Cell<bool>>>,
}
impl PreparedTabAttachment {
    pub(in crate::workspace_owner::projection) fn attach(
        self,
        projection: katana_ui_core::egui::text_command_surface::TabStripProjection,
        revision: u64,
    ) -> TabStripProjectionLease {
        let mut bridge =
            transport::LeasePort::new(self.session, revision, self.request, self.issued);
        bridge.activity = self.activity;
        TabStripProjectionLease::new(projection).with_proposal_port(bridge)
    }
}
impl RetainedTabSession {
    #[cfg(test)]
    pub(in crate::workspace_owner::projection) fn issue(
        owner_ref: &Rc<RefCell<WorkspaceAppOwner>>,
        owner: &mut WorkspaceAppOwner,
        root: uuid::Uuid,
        stamp: WorkspaceBindingStamp,
        revision: u64,
        catalog: TabCatalog,
    ) -> Result<TabStripProjectionLease, WorkspaceProjectionError> {
        Self::prepare(owner_ref, owner, root, stamp, revision, catalog)?.tab_strip(revision, false)
    }

    pub(in crate::workspace_owner::projection) fn prepare(
        owner_ref: &Rc<RefCell<WorkspaceAppOwner>>,
        owner: &mut WorkspaceAppOwner,
        root: uuid::Uuid,
        stamp: WorkspaceBindingStamp,
        revision: u64,
        mut catalog: TabCatalog,
    ) -> Result<super::super::chrome::WorkspaceChromeLease, WorkspaceProjectionError> {
        let session = Self::select_session(owner_ref, owner, root, &stamp, &catalog);
        catalog.bind_generation(session.display_identity)?;
        catalog.correlation = session.correlation.clone();
        let issued = drag_catalog::IssuedDragCatalog::new(owner, &catalog).map_err(|error| {
            crate::HostError::Projection(format!("invalid drag catalog: {error:?}"))
        })?;
        let projection = catalog.presentation(revision);
        session.refresh_port(owner_ref, stamp, revision, catalog)?;
        owner.projection.retained_tabs = Some(Rc::clone(&session));
        let attachment = PreparedTabAttachment {
            session,
            request: owner.inline_rename_request_generation,
            issued,
            activity: None,
        };
        Ok(super::super::chrome::WorkspaceChromeLease::normal(
            attachment, projection,
        ))
    }

    fn refresh_port(
        &self,
        owner: &Rc<RefCell<WorkspaceAppOwner>>,
        stamp: WorkspaceBindingStamp,
        revision: u64,
        catalog: TabCatalog,
    ) -> Result<(), WorkspaceProjectionError> {
        *self
            .port
            .try_borrow_mut()
            .map_err(|_| WorkspaceProjectionError::TabPortBorrow)? = Some(WorkspaceTabPort {
            owner: Rc::downgrade(owner),
            stamp,
            revision,
            catalog,
            outcomes: self.outcomes.clone(),
        });
        Ok(())
    }

    pub(in crate::workspace_owner) fn invalidate(&self) {
        self.active.set(false);
        self.display_carry.set(false);
    }

    fn matches_key(&self, actual: &CatalogSemanticKey) -> bool {
        let expected = self.expected.take();
        let matches = expected.as_ref() == Some(actual);
        self.expected.set(expected);
        matches
    }

    #[cfg(test)]
    pub(in crate::workspace_owner) fn matches_owner(&self, owner: &WorkspaceAppOwner) -> bool {
        matches!(self.checked_matches_owner(owner), Ok(true))
    }

    fn checked_matches_owner(
        &self,
        owner: &WorkspaceAppOwner,
    ) -> Result<bool, WorkspaceProjectionError> {
        let stamp = owner.binding_stamp()?;
        let mut catalog = TabCatalog::new(owner)?;
        let expected = self.expected.take();
        catalog.drag_offered = expected.as_ref().is_some_and(|key| key.drag_offered);
        self.expected.set(expected);
        Ok(self.active.get()
            && self.stamp.same_navigation_binding(&stamp)
            && self.matches_key(&catalog.semantic_key()))
    }
}
impl WorkspaceAppOwner {
    pub(in crate::workspace_owner) fn checked_queued_group_authorization(
        &self,
        token: uuid::Uuid,
    ) -> Result<bool, crate::GroupPopupApplyError> {
        let stamp = self.binding_stamp()?;
        let mut catalog = TabCatalog::new(self)?;
        let Some(session) = self.projection.retained_tabs.as_ref() else {
            return Ok(false);
        };
        let expected = session.expected.take();
        catalog.drag_offered = expected.as_ref().is_some_and(|key| key.drag_offered);
        session.expected.set(expected);
        Ok(session.active.get()
            && session.has_identity(token)
            && session.stamp.same_navigation_binding(&stamp)
            && session.matches_key(&catalog.semantic_key()))
    }
}
