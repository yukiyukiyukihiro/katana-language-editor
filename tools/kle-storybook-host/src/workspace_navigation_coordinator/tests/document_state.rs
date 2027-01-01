use super::{
    outer_state::OuterState,
    support::{
        ExistingDocuments, RegistrySnapshot, TestResult, existing_documents, hit, redo, reversed,
        with_fs, write,
    },
};
use crate::{Activation, WorkspaceNavigationCoordinator as Coordinator};
use std::{fs, rc::Rc};

#[test]
fn edit_history_and_readonly_policy_survive_document_switches() -> TestResult {
    with_fs(assert_history_survives)
}

fn assert_history_survives(root: &std::path::Path) -> TestResult {
    let mut loaded = existing_documents(root)?;
    let before = loaded.first_host.state();
    assert_readonly_host_survives(&mut loaded)?;
    assert_eq!(loaded.first_host.state(), before);
    assert_eq!((before.undo_len, before.redo_len), (1, 1));
    assert!(!before.read_only);
    redo(&loaded.first_host)?;
    assert_eq!(loaded.first_host.state().text, "edited");
    assert_eq!(loaded.first_host.state().undo_len, before.undo_len + 1);
    assert_eq!(loaded.first_host.state().redo_len, 0);
    loaded.assert_disk_unchanged()?;
    Ok(())
}

fn assert_readonly_host_survives(loaded: &mut ExistingDocuments) -> TestResult {
    let readonly = loaded.second_host.state();
    assert!(readonly.read_only);
    loaded.coordinator.select_filename(&loaded.first, true)?;
    assert_same_host(&loaded.coordinator, &loaded.first_host)?;
    loaded.coordinator.select_filename(&loaded.second, false)?;
    assert_same_host(&loaded.coordinator, &loaded.second_host)?;
    assert_eq!(loaded.second_host.state(), readonly);
    loaded.coordinator.select_filename(&loaded.first, true)?;
    assert_same_host(&loaded.coordinator, &loaded.first_host)?;
    Ok(())
}

fn assert_same_host(coordinator: &Coordinator, host: &crate::FunctionalEditorHost) -> TestResult {
    let active = coordinator.active_host().ok_or("active host")?;
    assert!(Rc::ptr_eq(&host.shared(), &active.shared()));
    assert_eq!(active.state(), host.state());
    Ok(())
}

#[test]
fn external_disk_change_does_not_reload_registered_buffer() -> TestResult {
    with_fs(assert_disk_change)
}

fn assert_disk_change(root: &std::path::Path) -> TestResult {
    let path = write(root, "external.md", b"disk-one")?;
    let other = write(root, "other.md", b"other")?;
    let mut coordinator = Coordinator::new();
    coordinator.select_filename(&path, false)?;
    let original = coordinator.active_host().ok_or("host")?.clone();
    coordinator.select_filename(&other, false)?;
    fs::write(&path, b"disk-two")?;
    assert_eq!(
        coordinator.select_filename(&path, true)?,
        Activation::Reused
    );
    assert_same_host(&coordinator, &original)?;
    assert_eq!(original.state().text, "disk-one");
    assert_eq!(
        coordinator.select_markdown_hit(&hit(&path, 3, reversed(9, 0)), false)?,
        Activation::Reused
    );
    assert_eq!(coordinator.scroll_to_line(), Some(3));
    assert_eq!(fs::read(&path)?, b"disk-two");
    Ok(())
}

#[test]
fn deleted_loaded_filename_is_missing_but_markdown_reuses_host() -> TestResult {
    with_fs(|root| {
        let mut loaded = existing_documents(root)?;
        loaded
            .coordinator
            .select_markdown_hit(&hit(&loaded.second, 13, 0..0), false)?;
        loaded.coordinator.set_search_modal_open(true);
        fs::remove_file(&loaded.first)?;
        assert_deleted_gate(&mut loaded)?;
        assert_deleted_reuse(&mut loaded)?;
        assert_eq!(fs::read(&loaded.second)?, b"beta");
        assert!(!loaded.first.try_exists()?);
        Ok(())
    })
}

fn assert_deleted_gate(loaded: &mut ExistingDocuments) -> TestResult {
    let hosts = [loaded.first_host.clone(), loaded.second_host.clone()];
    let before = RegistrySnapshot::capture(&loaded.coordinator, &hosts);
    let outer = OuterState::capture(&loaded.coordinator);
    assert_eq!(
        loaded.coordinator.select_filename(&loaded.first, true)?,
        Activation::Missing
    );
    before.assert_unchanged(&mut loaded.coordinator)?;
    outer.assert_unchanged(&loaded.coordinator);
    Ok(())
}

fn assert_deleted_reuse(loaded: &mut ExistingDocuments) -> TestResult {
    let before = loaded.first_host.state();
    let result = loaded
        .coordinator
        .select_markdown_hit(&hit(&loaded.first, 2, reversed(7, 0)), true)?;
    assert_eq!(result, Activation::Reused);
    assert_eq!(
        loaded.coordinator.active_path(),
        Some(loaded.first.as_path())
    );
    assert_same_host(&loaded.coordinator, &loaded.first_host)?;
    assert_eq!(loaded.first_host.state(), before);
    assert_eq!(loaded.coordinator.scroll_to_line(), Some(2));
    assert_eq!(
        loaded.coordinator.active_view_mode(),
        crate::WorkspaceViewMode::CodeOnly
    );
    assert!(!loaded.coordinator.search_modal_open());
    Ok(())
}
