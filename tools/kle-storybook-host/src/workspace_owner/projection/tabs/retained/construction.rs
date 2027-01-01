use super::{RetainedTabSession, TabCatalog, relay};
use crate::{WorkspaceAppOwner, WorkspaceBindingStamp};
use katana_ui_core::egui::text_command_surface::TabStripProposalPortHandle;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct Construction<'a> {
    owner: &'a Rc<RefCell<WorkspaceAppOwner>>,
    root: uuid::Uuid,
    stamp: WorkspaceBindingStamp,
    catalog: &'a TabCatalog,
    owner_state: &'a WorkspaceAppOwner,
    display_identity: Option<uuid::Uuid>,
}

impl RetainedTabSession {
    pub(super) fn new(
        owner: &Rc<RefCell<WorkspaceAppOwner>>,
        root: uuid::Uuid,
        stamp: WorkspaceBindingStamp,
        catalog: &TabCatalog,
        owner_state: &WorkspaceAppOwner,
        display_identity: Option<uuid::Uuid>,
    ) -> Rc<Self> {
        Construction {
            owner,
            root,
            stamp,
            catalog,
            owner_state,
            display_identity,
        }
        .build()
    }
}

impl Construction<'_> {
    fn build(self) -> Rc<RetainedTabSession> {
        let mailbox = Rc::new(RefCell::new(None));
        let proposals = TabStripProposalPortHandle::new(relay::ProposalRelay(Rc::clone(&mailbox)));
        let identity = uuid::Uuid::new_v4();
        Rc::new(RetainedTabSession {
            owner: Rc::downgrade(self.owner),
            root: self.root,
            active: Cell::new(true),
            identity,
            display_identity: self.display_identity.unwrap_or(identity),
            display_carry: Cell::new(false),
            stamp: self.stamp,
            correlation: self.catalog.correlation.clone(),
            request_generation: RetainedTabSession::request_generation(self.owner_state),
            expected: Cell::new(Some(self.catalog.semantic_key())),
            port: Rc::new(RefCell::new(None)),
            proposals: RefCell::new(proposals),
            mailbox,
            dispatching: Cell::new(false),
            outcomes: self.owner_state.projection.tabs.clone(),
        })
    }
}
