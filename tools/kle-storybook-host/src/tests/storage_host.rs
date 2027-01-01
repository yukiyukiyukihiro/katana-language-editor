mod clean_save;
mod fixture;
mod revisions;

use crate::{
    FunctionalEditorHost as PublicHost, HostError, StorageError, context::ContextProjection,
};
use fixture::{FileFixture, apply, selected_file_host};
use katana_language_editor::editing::EditingError;
use std::error::Error;

#[test]
fn file_context_enables_save_and_memory_context_rejects_it() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("plain")?;
    let file_host = fixture.host(false)?;
    assert!(file_host.shared().borrow().storage.can_save());
    let menu = ContextProjection::for_state(&file_host.shared().borrow());
    assert_eq!(menu.items[0].id, "save");
    assert!(menu.items[0].enabled);
    assert_eq!(menu.items[1].id, "format");
    assert!(menu.items[1].enabled);

    let memory_host = PublicHost::with_document("plain", false)?;
    assert!(!memory_host.shared().borrow().storage.can_save());
    let memory_menu = ContextProjection::for_state(&memory_host.shared().borrow());
    assert!(!memory_menu.items[0].enabled);
    assert!(memory_menu.items.iter().all(|item| item.id != "format"));
    assert!(matches!(
        apply(&memory_host, vec!["save"]),
        Err(HostError::Storage(StorageError::Unconfigured))
    ));
    assert!(!memory_host.state().dirty);
    Ok(())
}

#[test]
fn bold_then_save_writes_the_selected_file_and_sets_clean_baseline() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = selected_file_host(&fixture, false)?;
    apply(&host, vec!["bold", "save"])?;

    assert_eq!(fixture.read()?, "**text**");
    assert_eq!(host.state().text, "**text**");
    assert!(!host.state().dirty);
    assert_eq!(host.state().undo_len, 1);
    assert_eq!(host.state().revision, 2);
    Ok(())
}

#[test]
fn undo_and_redo_after_save_remain_dirty_until_resaved() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = selected_file_host(&fixture, false)?;
    apply(&host, vec!["bold", "save"])?;
    apply(&host, vec!["undo"])?;
    assert!(host.state().dirty);
    assert_eq!(fixture.read()?, "**text**");

    apply(&host, vec!["redo"])?;
    assert!(host.state().dirty);
    assert_eq!(host.state().text, "**text**");
    apply(&host, vec!["save"])?;
    assert!(!host.state().dirty);
    Ok(())
}

#[test]
fn save_then_bold_flushes_original_and_leaves_host_dirty() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = selected_file_host(&fixture, false)?;
    apply(&host, vec!["save", "bold"])?;

    assert_eq!(fixture.read()?, "text");
    assert_eq!(host.state().text, "**text**");
    assert!(host.state().dirty);
    Ok(())
}

#[test]
fn no_op_same_text_transaction_preserves_dirty_state() -> Result<(), HostError> {
    let host = PublicHost::with_document("text", false)?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.move_selection(katana_language_editor::editing::ByteSelection::new(0, 4))?;
    let transaction = katana_language_editor::editing::EditTransaction::new(
        state.snapshot(),
        "changed",
        katana_language_editor::editing::ByteSelection::new(7, 7),
    )?;
    state.apply_transaction(transaction)?;
    assert!(state.is_dirty());
    let revision = state.snapshot().revision();
    let transaction = katana_language_editor::editing::EditTransaction::new(
        state.snapshot(),
        state.snapshot().text(),
        state.snapshot().selection(),
    )?;
    state.apply_transaction(transaction)?;
    assert_eq!(state.snapshot().revision(), revision);
    assert!(state.is_dirty());
    Ok(())
}

#[test]
fn unknown_command_rejects_whole_batch_without_file_or_document_changes()
-> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = selected_file_host(&fixture, false)?;
    let before = host.state();

    assert!(matches!(
        apply(&host, vec!["bold", "save", "unknown"]),
        Err(HostError::UnsupportedEvent)
    ));
    assert_eq!(fixture.read()?, "text");
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn external_file_change_rejects_save_and_preserves_both_sides() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = selected_file_host(&fixture, false)?;
    apply(&host, vec!["bold"])?;
    let before = host.state();
    fixture.write("foreign")?;

    assert!(matches!(
        apply(&host, vec!["save"]),
        Err(HostError::Storage(StorageError::ExternalChange { .. }))
    ));
    assert_eq!(fixture.read()?, "foreign");
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn read_only_host_rejects_save_without_mutation() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = fixture.host(true)?;
    let before = host.state();

    assert!(matches!(
        host.shared().borrow_mut().prepare_save(),
        Err(HostError::Editing(EditingError::ReadOnly))
    ));
    assert_eq!(fixture.read()?, "text");
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn saving_unmodified_file_does_not_add_history_or_revision() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = fixture.host(false)?;
    let before = host.state();

    apply(&host, vec!["save"])?;
    assert_eq!(fixture.read()?, "text");
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn clean_memory_save_reports_unconfigured_without_changes() -> Result<(), HostError> {
    let host = PublicHost::with_document("text", false)?;
    let before = host.state();
    assert!(matches!(
        apply(&host, vec!["save"]),
        Err(HostError::Storage(StorageError::Unconfigured))
    ));
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn clean_save_does_not_write_readonly_file() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    std::fs::write(&path, "text")?;
    let host = PublicHost::with_file(&path, false)?;
    let original_permissions = std::fs::metadata(&path)?.permissions();
    let mut readonly_permissions = original_permissions.clone();
    readonly_permissions.set_readonly(true);
    std::fs::set_permissions(&path, readonly_permissions)?;

    let result = apply(&host, vec!["save"]);

    std::fs::set_permissions(&path, original_permissions)?;
    result?;
    assert_eq!(std::fs::read_to_string(&path)?, "text");
    assert!(!host.state().dirty);
    Ok(())
}
