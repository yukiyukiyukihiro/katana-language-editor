use super::{LeaseFactory, ROOT_ID};
use crate::FunctionalEditorHost;
use katana_language_editor::editing::EditTransaction;
use katana_language_editor::markdown::MarkdownOperation;
use katana_ui_core::text_surface::TextSurfaceFocusRequest;

#[test]
fn cloned_host_and_repeated_projection_keep_document_identity() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("same body", false)
        .map_err(|error| error.to_string())?;
    let cloned = host.clone();
    let first = LeaseFactory::new(&host).document_state_id();
    assert_eq!(first, LeaseFactory::new(&host).document_state_id());
    assert_eq!(first, LeaseFactory::new(&cloned).document_state_id());
    assert_ne!(first.as_str(), ROOT_ID);
    Ok(())
}

#[test]
fn identical_content_in_independent_hosts_has_distinct_document_identity() -> Result<(), String> {
    let first_host = FunctionalEditorHost::with_document("same body", false)
        .map_err(|error| error.to_string())?;
    let second_host = FunctionalEditorHost::with_document("same body", false)
        .map_err(|error| error.to_string())?;
    assert_ne!(
        LeaseFactory::new(&first_host).document_state_id(),
        LeaseFactory::new(&second_host).document_state_id()
    );
    Ok(())
}

#[test]
fn state_transaction_and_history_do_not_change_document_identity() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("same body", false)
        .map_err(|error| error.to_string())?;
    let before = LeaseFactory::new(&host).document_state_id();
    let shared = host.shared();
    let mut staged = shared.borrow().clone();
    let snapshot = staged.snapshot().clone();
    let transaction = EditTransaction::new(&snapshot, "new body!", snapshot.selection())
        .map_err(|error| error.to_string())?;
    staged
        .apply_transaction(transaction)
        .map_err(|error| error.to_string())?;
    *shared.borrow_mut() = staged;
    assert_eq!(before, LeaseFactory::new(&host).document_state_id());
    shared
        .borrow_mut()
        .undo()
        .map_err(|error| error.to_string())?;
    assert_eq!(before, LeaseFactory::new(&host).document_state_id());
    shared
        .borrow_mut()
        .redo()
        .map_err(|error| error.to_string())?;
    assert_eq!(before, LeaseFactory::new(&host).document_state_id());
    Ok(())
}

#[test]
fn authoring_projection_requests_text_focus_once_for_toolbar_edit() -> Result<(), String> {
    let host =
        FunctionalEditorHost::with_document("body", false).map_err(|error| error.to_string())?;
    let state = host.shared();
    assert!(project_focus(&host)?.is_none());

    state
        .borrow_mut()
        .apply_operation(MarkdownOperation::Heading1)
        .map_err(|error| error.to_string())?;
    let edited = project_focus(&host)?;
    let request = edited
        .as_ref()
        .ok_or("authoring edit did not request text focus")?;
    assert_eq!(request.token.as_str(), "kle.authoring.focus.1");
    assert!(request.focused);

    state
        .borrow_mut()
        .undo()
        .map_err(|error| error.to_string())?;
    assert_eq!(project_focus(&host)?, edited);
    Ok(())
}

fn project_focus(host: &FunctionalEditorHost) -> Result<Option<TextSurfaceFocusRequest>, String> {
    let state = host.shared();
    let snapshot = state.borrow().snapshot().clone();
    LeaseFactory::new(host)
        .text(&state, &snapshot, Vec::new())
        .map(|text| text.focus_request)
        .map_err(|error| error.to_string())
}
