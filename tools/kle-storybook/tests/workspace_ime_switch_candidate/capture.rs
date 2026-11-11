use super::{TestResult, fixture::Fixture};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootRecord;
use kle_storybook_host::{ActiveDocumentView, DocumentState, WorkspaceDocumentView};
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Capture {
    hosts: Vec<(DocumentState, Option<String>)>,
    active: ActiveDocumentView,
    raw_active: Option<usize>,
    documents: Vec<WorkspaceDocumentView>,
    pending: Vec<PathBuf>,
    epoch: u64,
    disk: Vec<(PathBuf, Vec<u8>)>,
}

impl Capture {
    pub fn new(fixture: &Fixture) -> TestResult<Self> {
        let owner = fixture.owner.borrow();
        let view = owner.view();
        Ok(Self {
            hosts: fixture
                .hosts
                .iter()
                .map(|host| (host.state(), host.last_effect_error()))
                .collect(),
            active: view.active,
            raw_active: view.raw_active_index,
            documents: view.documents,
            pending: view.pending,
            epoch: view.binding_epoch?,
            disk: fixture.disk()?,
        })
    }

    pub fn unchanged(&self, fixture: &Fixture) -> TestResult {
        assert_eq!(&Self::new(fixture)?, self);
        Ok(())
    }
}

pub(super) fn same_projection(
    before: &EguiTextCommandSurfaceHostRootRecord,
    after: &EguiTextCommandSurfaceHostRootRecord,
) {
    assert_eq!(after.identity(), before.identity());
    assert_eq!(
        after.presentation_revision(),
        before.presentation_revision()
    );
    assert!(!after.record_hash().is_empty(), "{after:?}");
}

pub(super) fn newer_projection(
    before: &EguiTextCommandSurfaceHostRootRecord,
    after: &EguiTextCommandSurfaceHostRootRecord,
) {
    assert_eq!(after.identity(), before.identity());
    assert!(
        after.presentation_revision() > before.presentation_revision(),
        "before={before:?}, after={after:?}"
    );
}
