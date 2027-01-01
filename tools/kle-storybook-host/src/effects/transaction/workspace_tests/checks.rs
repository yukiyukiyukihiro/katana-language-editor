use super::helpers::*;
use crate::{
    DocumentState,
    search_navigation::delivery::{ProjectionDelivery, Receipt},
    workspace_owner::document_search::DocumentSearchSession,
};
use katana_ui_core::text_surface::{
    TextSurfaceEvent, TextSurfaceScrollRequest, TextSurfaceScrollRequestRejection,
    TextSurfaceScrollRequestToken,
};
use std::rc::Rc;

struct Saved {
    document: DocumentState,
    session: DocumentSearchSession,
    pending: Option<TextSurfaceScrollRequest>,
    search: Option<String>,
    receipts: Vec<Rc<Receipt>>,
}

impl Saved {
    fn capture(fixture: &WorkspaceFixture) -> Self {
        let shared = fixture.host.shared();
        let state = shared.borrow();
        Self {
            document: fixture.host.state(),
            session: fixture.session.clone(),
            pending: state.search_navigation.pending(),
            search: state.search.as_ref().map(|search| search.query.clone()),
            receipts: recovery_receipts(&fixture.host),
        }
    }

    fn assert_unchanged(&self, fixture: &WorkspaceFixture) {
        let after = Self::capture(fixture);
        assert_eq!(after.document, self.document);
        assert_eq!(after.session, self.session);
        assert_eq!(after.pending, self.pending);
        assert_eq!(after.search, self.search);
        assert_eq!(after.receipts.len(), 1);
        assert!(Rc::ptr_eq(&self.receipts[0], &after.receipts[0]));
    }
}

pub(super) fn assert_rejected_batch_is_atomic(fixture: &mut WorkspaceFixture) -> TestResult {
    let before = Saved::capture(fixture);
    assert_eq!(before.receipts.len(), 1);
    let result = apply_workspace(&fixture.host, &mut fixture.session, query_and_save_batch());
    assert!(matches!(
        result,
        Err(crate::HostError::Storage(
            crate::StorageError::ExternalChange { .. }
        ))
    ));
    before.assert_unchanged(fixture);
    assert_eq!(std::fs::read(&fixture.path)?, b"external change");
    Ok(())
}

pub(super) fn retry_commits_recovery(fixture: &mut WorkspaceFixture) -> TestResult {
    apply_workspace(&fixture.host, &mut fixture.session, query_batch())?;
    assert_session(fixture);
    assert!(recovery_receipts(&fixture.host).is_empty());
    Ok(())
}

fn assert_session(fixture: &WorkspaceFixture) {
    let mut expected = DocumentSearchSession::default();
    let shared = fixture.host.shared();
    let state = shared.borrow();
    expected.capture(&state);
    assert_eq!(fixture.session, expected);
    assert_eq!(state.search.as_ref().map(|s| s.query.as_str()), Some(QUERY));
}

pub(super) fn assert_save_committed(fixture: &WorkspaceFixture) -> TestResult {
    assert_eq!(std::fs::read_to_string(&fixture.path)?, DIRTY_TEXT);
    assert!(!fixture.host.state().dirty);
    assert!(recovery_receipts(&fixture.host).is_empty());
    assert_eq!(
        fixture.host.shared().borrow().search_navigation.pending(),
        None
    );
    assert_session(fixture);
    Ok(())
}

pub(super) fn assert_old_port_still_delivers(
    fixture: &WorkspaceFixture,
    old_port: ProjectionDelivery,
    old_token: TextSurfaceScrollRequestToken,
) {
    old_port
        .capture(&[TextSurfaceEvent::ScrollRequestRejected {
            token: old_token,
            reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
        }])
        .reject();
    assert_eq!(recovery_receipts(&fixture.host).len(), 1);
}
