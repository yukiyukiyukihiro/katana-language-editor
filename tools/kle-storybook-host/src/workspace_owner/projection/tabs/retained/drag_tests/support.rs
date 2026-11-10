use super::super::{
    RetainedTabSession, TabCatalog, drag_catalog::IssuedDragCatalog, transport::LeasePort,
};
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{WorkspaceAppOwner, WorkspaceTabOutcome};
use katana_ui_core::egui::text_command_surface::{
    TabStripCorrelation, TabStripProposalPortHandle, TabStripTabTarget,
};
use std::{cell::RefCell, error::Error, path::PathBuf, rc::Rc};

mod availability;
mod closing;
mod terminal;

pub(super) type TestResult<T = ()> = Result<T, Box<dyn Error>>;

pub(super) struct Case {
    pub owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub path: PathBuf,
    pub settings: PathBuf,
    pub root: uuid::Uuid,
    pub _directory: tempfile::TempDir,
}

pub(super) struct Port {
    handle: TabStripProposalPortHandle,
    correlation: TabStripCorrelation,
    target: TabStripTabTarget,
    second: TabStripTabTarget,
}

impl Case {
    pub fn new() -> TestResult<Self> {
        let fixture = Fixture::new(Some(0), false)?;
        let settings = fixture.directory.path().join("settings.json");
        Ok(Self {
            owner: Rc::new(RefCell::new(fixture.owner)),
            path: fixture.paths[0].clone(),
            settings,
            root: uuid::Uuid::new_v4(),
            _directory: fixture.directory,
        })
    }

    pub fn issue(&mut self) -> TestResult<Port> {
        let mut owner = self.owner.borrow_mut();
        owner.projection.revision += 1;
        let revision = owner.projection.revision;
        let stamp = owner.binding_stamp()?;
        let mut catalog = TabCatalog::new(&owner)?;
        catalog.drag_offered = true;
        let _lease =
            RetainedTabSession::issue(&self.owner, &mut owner, self.root, stamp, revision, catalog)
                .map_err(|error| format!("issue: {error:?}"))?;
        let session = owner
            .projection
            .retained_tabs
            .clone()
            .ok_or("missing session")?;
        Self::port(&owner, &session, revision)
    }

    fn port(
        owner: &WorkspaceAppOwner,
        session: &Rc<RetainedTabSession>,
        revision: u64,
    ) -> TestResult<Port> {
        let shared = session.port.borrow();
        let catalog = &shared.as_ref().ok_or("missing issued catalog")?.catalog;
        let target = catalog.tabs.first().ok_or("missing target")?.target.clone();
        let second = catalog
            .tabs
            .get(1)
            .ok_or("missing second target")?
            .target
            .clone();
        let issued = IssuedDragCatalog::new(owner, catalog)
            .map_err(|error| format!("issued catalog: {error:?}"))?;
        let handle = TabStripProposalPortHandle::new(LeasePort::new(
            Rc::clone(session),
            revision,
            owner.inline_rename_request_generation,
            issued,
        ));
        Ok(Port {
            handle,
            correlation: session.correlation.clone(),
            target,
            second,
        })
    }

    pub fn last(&self) -> Option<WorkspaceTabOutcome> {
        self.owner.borrow().projection.tabs.drain().pop()
    }
}
