use super::LeaseFactory;
use crate::event_batch::EventBatch;
use katana_ui_core::text_surface::{TextSurfaceEvent, TextSurfaceHistoryOperation};

#[test]
fn preview_route_ignores_empty_batches() {
    let batch = EventBatch {
        text: Vec::new(),
        toolbar: Vec::new(),
        search: Vec::new(),
    };
    assert!(LeaseFactory::preview_effect(false, batch).is_ok_and(|effect| effect.is_none()));
}

#[test]
fn preview_route_rejects_dialog_batches_before_effect_construction() {
    let batch = EventBatch {
        text: Vec::new(),
        toolbar: Vec::new(),
        search: Vec::new(),
    };
    assert!(LeaseFactory::preview_effect(true, batch).is_err());
}

#[test]
fn preview_route_rejects_nonempty_batches_when_kuc_consumes_them() -> Result<(), String> {
    let batch = EventBatch {
        text: vec![TextSurfaceEvent::HistoryRequested(
            TextSurfaceHistoryOperation::Undo,
        )],
        toolbar: Vec::new(),
        search: Vec::new(),
    };
    let effect = match LeaseFactory::preview_effect(false, batch) {
        Ok(Some(effect)) => effect,
        Ok(None) => return Err("nonempty preview batch was ignored".into()),
        Err(error) => return Err(format!("preview route rejected early: {error:?}")),
    };
    assert!(effect.consume_once().is_err());
    Ok(())
}

#[test]
fn preview_context_menu_resolution_fails_closed() {
    assert!(LeaseFactory::preview_context_menu_resolver("ingest_clipboard", true).is_err());
}

#[test]
fn preview_host_forks_nonempty_navigation_journal() -> Result<(), Box<dyn std::error::Error>> {
    let host = crate::FunctionalEditorHost::new()?;
    let state = host.shared();
    reject_navigation(&mut state.borrow_mut())?;
    let before = navigation_receipts(&state.borrow());
    assert_eq!(before.len(), 1);
    let projection = host.allocate_projection_revision()?;
    let preview = host.isolated_history_preview(&state.borrow(), projection)?;
    reject_navigation(&mut preview.shared().borrow_mut())?;
    assert_eq!(navigation_receipts(&preview.shared().borrow()).len(), 2);
    let after = navigation_receipts(&state.borrow());
    assert_eq!(after.len(), 1);
    assert!(std::rc::Rc::ptr_eq(&before[0], &after[0]));
    Ok(())
}

fn reject_navigation(state: &mut crate::host::State) -> Result<(), Box<dyn std::error::Error>> {
    let revision = state.snapshot().revision();
    state
        .search_navigation
        .activate_gutter(0, revision, state.latest_projection_revision)?;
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
            reason:
                katana_ui_core::text_surface::TextSurfaceScrollRequestRejection::LogicalRowNotFound,
        }])
        .reject();
    Ok(())
}

fn navigation_receipts(
    state: &crate::host::State,
) -> Vec<std::rc::Rc<crate::search_navigation::delivery::Receipt>> {
    let mut navigation = state.search_navigation.clone();
    let binding = navigation.current_binding();
    navigation.plan_recovery(binding)
}
