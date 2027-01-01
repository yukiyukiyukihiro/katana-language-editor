use super::{
    Case, SelectionIntent, TestResult, WorkspaceBulkClose, WorkspaceDiagnosticNavigationError,
};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};

#[test]
fn diagnostic_navigation_uses_the_first_duplicate_raw_path_for_source_and_jump() -> TestResult {
    use katana_language_editor::HostProjectionProvider;
    let mut case = Case::new()?;
    let (original, first_slot) = append_duplicate_with_different_text(&case)?;
    case.provider.synchronize_lease().map_err(super::debug)?;
    let (navigation, id) = case.issue()?;
    let matching = navigation
        .rows()
        .iter()
        .filter(|row| row.diagnostic.file == case.path && row.diagnostic.rule_id == "MD047")
        .count();
    assert_eq!(matching, 1);
    case.provider
        .activate_diagnostic(navigation, &id)?
        .binding_epoch?;
    let owner = case.owner.borrow();
    assert_eq!(owner.view().raw_active_index, first_slot);
    assert_eq!(
        owner
            .coordinator
            .active_host()
            .ok_or("active host")?
            .state()
            .text,
        original
    );
    Ok(())
}

fn append_duplicate_with_different_text(case: &Case) -> TestResult<(String, Option<usize>)> {
    let original = std::fs::read_to_string(&case.path)?;
    let mut owner = case.owner.borrow_mut();
    owner
        .select_document(&case.path, SelectionIntent::Foreground)?
        .binding_epoch?;
    let first_slot = owner.view().raw_active_index;
    std::fs::write(&case.path, "# Different buffer\n")?;
    let duplicate = crate::FunctionalEditorHost::with_file(&case.path, false)?;
    owner.coordinator.owner_registry_step(|registry| {
        Records::push(registry, &case.path, false, Payload::Text(duplicate));
    });
    owner.diagnostic_report()?;
    Ok((original, first_slot))
}

#[test]
fn diagnostic_navigation_loads_a_read_only_tab_without_enabling_save() -> TestResult {
    let case = Case::new()?;
    let (navigation, id) = case.issue()?;
    case.owner.borrow_mut().context.policy.read_only = true;
    let original = std::fs::read_to_string(&case.path)?;
    case.provider
        .activate_diagnostic(navigation, &id)?
        .binding_epoch?;
    let owner = case.owner.borrow();
    let host = owner.coordinator.active_host().ok_or("active host")?;
    assert!(host.state().read_only);
    assert!(matches!(
        host.shared().borrow_mut().prepare_save(),
        Err(crate::HostError::Editing(
            katana_language_editor::editing::EditingError::ReadOnly
        ))
    ));
    assert_eq!(host.state().text, original);
    assert_eq!(std::fs::read_to_string(&case.path)?, original);
    Ok(())
}

#[test]
fn diagnostic_navigation_installs_the_snapshot_it_checked_without_reading_again() -> TestResult {
    let case = Case::new()?;
    let original = std::fs::read_to_string(&case.path)?;
    let (navigation, id) = case.issue()?;
    let row = navigation
        .rows()
        .iter()
        .find(|row| row.id() == &id)
        .ok_or("missing row")?;
    let mut owner = case.owner.borrow_mut();
    let prepared = row.prepare_jump(&owner)?;
    let replacement = "# Changed on disk\n";
    std::fs::write(&case.path, replacement)?;

    let operation = prepared.commit(&mut owner)?;

    operation.binding_epoch?;
    let crate::ActiveDocumentView::Text { path, state } = owner.view().active else {
        return Err("diagnosed document did not open".into());
    };
    assert_eq!(path, case.path);
    assert_eq!(state.text, original);
    assert_eq!(
        owner.view().scroll_to_line,
        Some(row.diagnostic.range.start_line)
    );
    assert_eq!(std::fs::read_to_string(path)?, replacement);
    Ok(())
}

#[test]
fn diagnostic_navigation_does_not_install_a_prepared_host_in_a_reopened_record() -> TestResult {
    let case = Case::new()?;
    let (navigation, id) = case.issue()?;
    let row = navigation
        .rows()
        .iter()
        .find(|row| row.id() == &id)
        .ok_or("missing row")?;
    let mut owner = case.owner.borrow_mut();
    let prepared = row.prepare_jump(&owner)?;
    owner
        .close_documents_bulk(WorkspaceBulkClose::Others(0))?
        .binding_epoch?;
    owner
        .select_document(&case.path, SelectionIntent::Background)?
        .binding_epoch?;
    assert!(matches!(
        prepared.commit(&mut owner),
        Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic)
    ));
    let view = owner.view();
    assert_eq!(view.raw_active_index, Some(0));
    assert_eq!(view.scroll_to_line, None);
    assert!(
        view.documents
            .iter()
            .any(|doc| doc.path == case.path && !doc.loaded)
    );
    Ok(())
}
