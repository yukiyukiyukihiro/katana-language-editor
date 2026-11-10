use super::super::{RetainedTabSession, transport::LeasePort};
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{WorkspaceAppOwner, WorkspaceLeaseProvider};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupTarget, TabStripProposal, TabStripProposalOperation,
    TabStripProposalOrigin, TabStripProposalPortError, TabStripProposalPortHandle,
    TabStripSwatchTarget, TabStripText,
};
use std::{cell::RefCell, error::Error, path::PathBuf, rc::Rc};

pub(super) type TestResult<T = ()> = Result<T, Box<dyn Error>>;

pub(super) struct Case {
    pub owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub port: TabStripProposalPortHandle,
    pub correlation: TabStripCorrelation,
    pub group: TabStripGroupTarget,
    pub swatch: TabStripSwatchTarget,
    pub paths: [PathBuf; 5],
    pub directory: tempfile::TempDir,
}

impl Case {
    pub fn new() -> TestResult<Self> {
        let fixture = Fixture::new(Some(0), false)?;
        let owner = Rc::new(RefCell::new(fixture.owner));
        let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
        let _lease = provider
            .retain_lease()
            .map_err(|error| format!("lease: {error:?}"))?;
        let session = owner
            .borrow()
            .projection
            .retained_tabs
            .clone()
            .ok_or("missing session")?;
        let (group, swatch) = targets(&session)?;
        let port = lease_port(&owner, &session)?;
        Ok(Self {
            owner,
            port,
            correlation: session.correlation.clone(),
            group,
            swatch,
            paths: fixture.paths,
            directory: fixture.directory,
        })
    }

    pub fn forward(
        &mut self,
        nonce: u64,
        operation: TabStripProposalOperation,
    ) -> Result<(), TabStripProposalPortError> {
        self.forward_from(nonce, operation, TabStripProposalOrigin::GroupPopup)
    }

    pub fn forward_from(
        &mut self,
        nonce: u64,
        operation: TabStripProposalOperation,
        origin: TabStripProposalOrigin,
    ) -> Result<(), TabStripProposalPortError> {
        self.port.forward_once(
            TabStripProposal::new(nonce, self.correlation.clone(), operation).with_origin(origin),
        )
    }

    pub fn operation(&self, kind: Kind) -> TabStripProposalOperation {
        let group = self.group.clone();
        match kind {
            Kind::Rename => TabStripProposalOperation::RenameGroup {
                group,
                name: TabStripText::new("First"),
            },
            Kind::Recolor => TabStripProposalOperation::RecolorGroup {
                group,
                swatch: self.swatch.clone(),
            },
            Kind::Ungroup => TabStripProposalOperation::Ungroup(group),
            Kind::Close => TabStripProposalOperation::CloseGroup(group),
        }
    }

    pub fn rename(&self, name: &str) -> TabStripProposalOperation {
        TabStripProposalOperation::RenameGroup {
            group: self.group.clone(),
            name: TabStripText::new(name),
        }
    }

    pub fn origin_operation(
        &self,
        header: bool,
    ) -> (TabStripProposalOperation, TabStripProposalOrigin) {
        if header {
            (
                TabStripProposalOperation::SetGroupCollapsed {
                    group: self.group.clone(),
                    collapsed: true,
                },
                TabStripProposalOrigin::GroupHeader,
            )
        } else {
            (
                self.operation(Kind::Ungroup),
                TabStripProposalOrigin::ContextMenu,
            )
        }
    }
}

fn lease_port(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
    session: &Rc<RetainedTabSession>,
) -> TestResult<TabStripProposalPortHandle> {
    let borrowed = owner.borrow();
    let port = session.port.borrow();
    let current = port.as_ref().ok_or("missing port")?;
    Ok(TabStripProposalPortHandle::new(LeasePort::new(
        Rc::clone(session),
        borrowed.projection.revision,
        borrowed.inline_rename_request_generation,
        super::super::drag_catalog::IssuedDragCatalog::new(&borrowed, &current.catalog)
            .map_err(|error| format!("issued catalog: {error:?}"))?,
    )))
}

fn targets(
    session: &RetainedTabSession,
) -> TestResult<(TabStripGroupTarget, TabStripSwatchTarget)> {
    let port = session.port.borrow();
    let catalog = &port.as_ref().ok_or("missing port")?.catalog;
    Ok((
        catalog
            .groups
            .first()
            .ok_or("missing group")?
            .target
            .clone(),
        catalog
            .colors
            .first()
            .ok_or("missing swatch")?
            .target
            .clone(),
    ))
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Rename,
    Recolor,
    Ungroup,
    Close,
}
