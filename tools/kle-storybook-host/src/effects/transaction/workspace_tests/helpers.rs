use super::super::super::{EventBatch, HostEffectApplier};
use crate::{
    FunctionalEditorHost,
    search_navigation::{ScrollBinding, delivery::Receipt},
    workspace_owner::document_search::DocumentSearchSession,
};
use katana_ui_core::{
    atom::TextAreaEvent,
    molecule::command_chrome::{CommandChromeSearchEvent, CommandChromeToolbarEvent},
    molecule::structured::SearchControlStripEvent,
    text_surface::{TextSurfaceEvent, TextSurfaceScrollRequestRejection},
};
use std::{path::PathBuf, rc::Rc};

const INITIAL_TEXT: &str = "first\nsecond";
pub(super) const DIRTY_TEXT: &str = "first\nsecond\nchanged";
pub(super) const QUERY: &str = "changed";
pub(super) type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) struct WorkspaceFixture {
    pub(super) _directory: tempfile::TempDir,
    pub(super) path: PathBuf,
    pub(super) host: FunctionalEditorHost,
    pub(super) session: DocumentSearchSession,
}

pub(super) fn apply_workspace(
    host: &FunctionalEditorHost,
    session: &mut DocumentSearchSession,
    batch: EventBatch,
) -> Result<(), crate::HostError> {
    let shared = host.shared();
    let state = shared.borrow();
    let revision = state.snapshot.revision();
    let projection = state.latest_projection_revision;
    drop(state);
    HostEffectApplier::apply_workspace_batch(
        &shared, revision, projection, batch, None, None, session,
    )
}

fn text_batch(events: Vec<TextSurfaceEvent>) -> EventBatch {
    EventBatch {
        text: events,
        toolbar: Vec::new(),
        search: Vec::new(),
    }
}

pub(super) fn query_and_save_batch() -> EventBatch {
    EventBatch {
        text: Vec::new(),
        toolbar: vec![CommandChromeToolbarEvent::CommandActivated {
            action_id: "save".into(),
        }],
        search: vec![CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::SearchQueryChanged(QUERY.into()),
        }],
    }
}

pub(super) fn query_batch() -> EventBatch {
    EventBatch {
        text: Vec::new(),
        toolbar: Vec::new(),
        search: query_and_save_batch().search,
    }
}

fn dirty_document(
    host: &FunctionalEditorHost,
    session: &mut DocumentSearchSession,
) -> Result<(), crate::HostError> {
    apply_workspace(
        host,
        session,
        text_batch(vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(DIRTY_TEXT.into())),
            TextSurfaceEvent::SelectionChanged {
                selection_start: 0,
                selection_end: 0,
            },
        ]),
    )
}

fn create_rejected_navigation(
    host: &FunctionalEditorHost,
    session: &mut DocumentSearchSession,
) -> TestResult {
    apply_workspace(
        host,
        session,
        text_batch(vec![TextSurfaceEvent::GutterRowActivated {
            logical_row: 1,
        }]),
    )?;
    let shared = host.shared();
    let delivery = shared.borrow().search_navigation.delivery_view();
    let token = shared
        .borrow()
        .search_navigation
        .pending()
        .ok_or("navigation request missing")?
        .token;
    delivery
        .capture(&[TextSurfaceEvent::ScrollRequestRejected {
            token,
            reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
        }])
        .reject();
    Ok(())
}

pub(super) fn recovery_receipts(host: &FunctionalEditorHost) -> Vec<Rc<Receipt>> {
    host.shared()
        .borrow()
        .search_navigation
        .clone()
        .plan_recovery(ScrollBinding::Standalone)
}

fn initialized_session(host: &FunctionalEditorHost) -> DocumentSearchSession {
    let mut session = DocumentSearchSession::default();
    session.capture(&host.shared().borrow());
    session
}

pub(super) fn workspace_fixture() -> TestResult<WorkspaceFixture> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    std::fs::write(&path, INITIAL_TEXT)?;
    let host = FunctionalEditorHost::with_file(&path, false)?;
    let mut session = initialized_session(&host);
    dirty_document(&host, &mut session)?;
    create_rejected_navigation(&host, &mut session)?;
    Ok(WorkspaceFixture {
        _directory: directory,
        path,
        host,
        session,
    })
}

pub(super) fn capture_delivery_port(
    fixture: &WorkspaceFixture,
) -> TestResult<(
    crate::search_navigation::delivery::ProjectionDelivery,
    katana_ui_core::text_surface::TextSurfaceScrollRequestToken,
)> {
    let state = fixture.host.shared();
    let borrowed = state.borrow();
    let navigation = &borrowed.search_navigation;
    let old_port = navigation.delivery_view();
    let old_token = navigation
        .pending()
        .ok_or("navigation request missing")?
        .token;
    Ok((old_port, old_token))
}
