use super::{
    PreparedTabAttachment, RetainedTabSession, TabCatalog, drag_catalog::IssuedDragCatalog,
};
use crate::{WorkspaceAppOwner, WorkspaceBindingStamp, WorkspaceProjectionError};
use std::rc::Rc;

impl PreparedTabAttachment {
    pub(in crate::workspace_owner::projection) fn attach_history(
        self,
        mut catalog: TabCatalog,
        revision: u64,
        active_dirty: bool,
    ) -> Result<
        katana_ui_core::egui::text_command_surface::TabStripProjectionLease,
        WorkspaceProjectionError,
    > {
        let projection = catalog.history_presentation(revision, active_dirty)?;
        self.session.refresh_history_port(revision, catalog)?;
        Ok(self.attach(projection, revision))
    }
}

impl RetainedTabSession {
    pub(in crate::workspace_owner::projection) fn refresh_history_port(
        &self,
        revision: u64,
        catalog: TabCatalog,
    ) -> Result<(), WorkspaceProjectionError> {
        let mut port = self
            .port
            .try_borrow_mut()
            .map_err(|_| WorkspaceProjectionError::TabPortBorrow)?;
        self.expected.set(Some(catalog.semantic_key()));
        *port = Some(super::WorkspaceTabPort {
            owner: self.owner.clone(),
            stamp: self.stamp.clone(),
            revision,
            catalog,
            outcomes: self.outcomes.clone(),
        });
        Ok(())
    }

    pub(in crate::workspace_owner::projection) fn capture_history(
        owner: &mut WorkspaceAppOwner,
        stamp: &WorkspaceBindingStamp,
    ) -> Result<super::super::super::chrome::WorkspaceChromeLease, WorkspaceProjectionError> {
        let (session, mut catalog) = Self::history_session(owner, stamp)?;
        catalog
            .bind_generation(session.display_identity)
            .map_err(WorkspaceProjectionError::Host)?;
        catalog.correlation = session.correlation.clone();
        /* WHY: source借用中の発行は、この時点のdrag情報だけを消費する。 */
        let issued = IssuedDragCatalog::new(owner, &catalog).map_err(Self::drag_catalog_error)?;
        let attachment = PreparedTabAttachment {
            session,
            request: owner.inline_rename_request_generation,
            issued,
            activity: None,
        };
        Ok(super::super::super::chrome::WorkspaceChromeLease::history(
            attachment, catalog,
        ))
    }

    fn history_session(
        owner: &WorkspaceAppOwner,
        stamp: &WorkspaceBindingStamp,
    ) -> Result<(Rc<Self>, TabCatalog), WorkspaceProjectionError> {
        let catalog = TabCatalog::new(owner).map_err(WorkspaceProjectionError::Host)?;
        let session = owner
            .projection
            .retained_tabs
            .as_ref()
            .cloned()
            .ok_or(WorkspaceProjectionError::MissingRetainedTabSession)?;
        let request = Self::request_generation(owner);
        if !session.active.get()
            || !session.stamp.same_navigation_binding(stamp)
            || !session.matches_key(&catalog.semantic_key())
            || !request.is_none_or(|request| session.request_generation == Some(request))
        {
            return Err(WorkspaceProjectionError::StaleRetainedTabSession);
        }
        Ok((session, catalog))
    }

    fn drag_catalog_error(
        error: super::drag_catalog::IssuedDragCatalogError,
    ) -> WorkspaceProjectionError {
        WorkspaceProjectionError::Host(crate::HostError::Projection(format!(
            "invalid drag catalog: {error:?}"
        )))
    }
}
