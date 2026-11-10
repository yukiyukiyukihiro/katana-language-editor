use super::{RetainedTabSession, TabCatalog};
use crate::{WorkspaceAppOwner, WorkspaceBindingStamp};
use std::{cell::RefCell, rc::Rc};

impl RetainedTabSession {
    pub(super) fn select_session(
        owner_ref: &Rc<RefCell<WorkspaceAppOwner>>,
        owner: &mut WorkspaceAppOwner,
        root: uuid::Uuid,
        stamp: &WorkspaceBindingStamp,
        catalog: &TabCatalog,
    ) -> Rc<Self> {
        let request = Self::request_generation(owner);
        let previous = owner.projection.retained_tabs.as_ref();
        if let Some(session) =
            previous.filter(|session| session.matches_projection(root, stamp, catalog, request))
        {
            return Rc::clone(session);
        }
        let display_identity =
            previous.and_then(|session| session.take_display_carry(root, stamp, catalog));
        owner.projection.invalidate_retained_tabs();
        Self::new(
            owner_ref,
            root,
            stamp.clone(),
            catalog,
            owner,
            display_identity,
        )
    }

    fn matches_projection(
        &self,
        root: uuid::Uuid,
        stamp: &WorkspaceBindingStamp,
        catalog: &TabCatalog,
        request: Option<uuid::Uuid>,
    ) -> bool {
        self.active.get()
            && self.root == root
            && self.stamp.same_navigation_binding(stamp)
            && self.matches_key(&catalog.semantic_key())
            && request.is_none_or(|request| self.request_generation == Some(request))
    }

    pub(super) fn request_generation(owner: &WorkspaceAppOwner) -> Option<uuid::Uuid> {
        owner
            .pending_inline_rename_group()
            .map(|_| owner.inline_rename_request_generation)
    }
}
