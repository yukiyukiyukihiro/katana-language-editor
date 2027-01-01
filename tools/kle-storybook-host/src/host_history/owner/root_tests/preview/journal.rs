use crate::{FunctionalEditorHost, search_navigation::delivery::Receipt};
use katana_ui_core::text_surface::{TextSurfaceEvent, TextSurfaceScrollRequestRejection};
use std::rc::Rc;

pub(super) fn seed(host: &FunctionalEditorHost) -> super::TestResult<Vec<Rc<Receipt>>> {
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let revision = state.snapshot().revision();
    let projection = state.latest_projection_revision;
    state
        .search_navigation
        .activate_gutter(0, revision, projection)?;
    let token = state
        .search_navigation
        .pending()
        .ok_or("gutter request missing")?
        .token;
    state
        .search_navigation
        .delivery_view()
        .capture(&[TextSurfaceEvent::ScrollRequestRejected {
            token,
            reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
        }])
        .reject();
    drop(state);
    let receipts = receipts(host);
    assert_eq!(receipts.len(), 1);
    Ok(receipts)
}

pub(super) fn assert_preserved(host: &FunctionalEditorHost, before: &[Rc<Receipt>]) {
    let after = receipts(host);
    assert_eq!(after.len(), before.len());
    for (original, actual) in before.iter().zip(&after) {
        assert!(Rc::ptr_eq(original, actual));
    }
}

fn receipts(host: &FunctionalEditorHost) -> Vec<Rc<Receipt>> {
    let mut navigation = host.shared().borrow().search_navigation.clone();
    let binding = navigation.current_binding();
    navigation.plan_recovery(binding)
}
