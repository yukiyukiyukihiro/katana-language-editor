use super::*;

fn error(value: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{value:?}"))
}

#[test]
fn owned_restore_receipt_matches_the_same_request_rc() -> TestResult {
    let host = FunctionalEditorHost::with_document("owned receipt", false)?;
    let mut editor = LeaseProvider::new(host.clone()).editor().map_err(error)?;
    let snapshot = capture(&context(), &mut editor)?;
    let request = Rc::new(snapshot.restore_request());
    let receipt = editor
        .prepare_ui_selection_restore()
        .map_err(error)?
        .restore_owned_once(Rc::clone(&request))
        .map_err(error)?;
    assert!(receipt.matches_request(&request));
    assert_eq!(host.state().text, "owned receipt");
    Ok(())
}

#[test]
fn owned_restore_receipt_rejects_a_separate_genuine_request_rc() -> TestResult {
    let host = FunctionalEditorHost::with_document("distinct receipt", false)?;
    let mut editor = LeaseProvider::new(host).editor().map_err(error)?;
    let snapshot = capture(&context(), &mut editor)?;
    let request = Rc::new(snapshot.restore_request());
    let receipt = editor
        .prepare_ui_selection_restore()
        .map_err(error)?
        .restore_owned_once(Rc::clone(&request))
        .map_err(error)?;
    let separate_request = Rc::new(snapshot.restore_request());
    assert!(!receipt.matches_request(&separate_request));
    Ok(())
}

#[test]
fn owned_lease_synchronizes_the_actual_root_before_owned_restore() -> TestResult {
    let host = FunctionalEditorHost::with_document("owned lease", false)?;
    let mut source_provider = LeaseProvider::new(host.clone());
    let mut editor = LeaseProvider::new(host).editor().map_err(error)?;
    let request = Rc::new(capture(&context(), &mut editor)?.restore_request());
    let lease = source_provider.synchronize_lease().map_err(error)?;
    let receipt = editor
        .prepare_ui_selection_restore_with_lease(lease)
        .map_err(error)?
        .restore_owned_once(Rc::clone(&request))
        .map_err(error)?;
    assert!(receipt.matches_request(&request));
    Ok(())
}

#[test]
fn owned_lease_restore_keeps_the_actual_workspace_owner_borrowed() -> TestResult {
    let mut fixture = super::prepared_restore::Fixture::new()?;
    let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&fixture.owner));
    let lease = provider.synchronize_lease().map_err(error)?;
    let request = Rc::new(fixture.snapshot.restore_request());
    let before = fixture.owner.borrow().view().active;
    let owner_guard = fixture.owner.borrow_mut();
    let receipt = fixture
        .editor
        .prepare_ui_selection_restore_with_lease(lease)
        .map_err(error)?
        .restore_owned_once(Rc::clone(&request))
        .map_err(error)?;
    assert!(receipt.matches_request(&request));
    drop(receipt);
    drop(owner_guard);
    assert_eq!(fixture.owner.borrow().view().active, before);
    Ok(())
}

#[test]
fn owned_restore_rejects_duplicate_same_request_after_receipt_drop() -> TestResult {
    let host = FunctionalEditorHost::with_document("duplicate receipt", false)?;
    let mut editor = LeaseProvider::new(host).editor().map_err(error)?;
    let request = Rc::new(capture(&context(), &mut editor)?.restore_request());
    let receipt = editor
        .prepare_ui_selection_restore()
        .map_err(error)?
        .restore_owned_once(Rc::clone(&request))
        .map_err(error)?;
    drop(receipt);
    assert!(matches!(
        editor
            .prepare_ui_selection_restore()
            .map_err(error)?
            .restore_owned_once(request),
        Err(KucUiSelectionRestoreError::DuplicateRequest)
    ));
    Ok(())
}

#[test]
fn owned_restore_refuses_a_request_from_another_actual_root() -> TestResult {
    let source = FunctionalEditorHost::with_document("other root", false)?;
    let target = FunctionalEditorHost::with_document("other root", false)?;
    let mut source_editor = LeaseProvider::new(source).editor().map_err(error)?;
    let request = Rc::new(capture(&context(), &mut source_editor)?.restore_request());
    let before = target.state();
    let mut target_editor = LeaseProvider::new(target.clone()).editor().map_err(error)?;
    assert!(matches!(
        target_editor
            .prepare_ui_selection_restore()
            .map_err(error)?
            .restore_owned_once(Rc::clone(&request)),
        Err(KucUiSelectionRestoreError::DifferentRoot)
    ));
    assert_eq!(target.state(), before);
    Ok(())
}
