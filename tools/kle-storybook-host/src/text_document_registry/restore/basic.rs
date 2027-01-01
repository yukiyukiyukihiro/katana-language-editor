use super::super::{
    Activation, TestResult, TextDocumentRegistry, active, checkpoint::Checkpoint, edit,
    fixture::LoadedDocuments, same_host, with_fs, write,
};
use super::support::{assert_fresh, edited_history};
use crate::HostError;
use katana_language_editor::editing::{ByteSelection, EditingError};
use std::{fs, path::Path};

fn assert_empty_queue_is_noop(root: &Path) -> TestResult {
    let mut registry = TextDocumentRegistry::new();
    let empty = Checkpoint::capture(&registry)?;
    assert_eq!(registry.restore_last_text(false)?, None);
    assert_eq!(registry.open_count(), 0);
    empty.assert_unchanged(&registry)?;
    let mut loaded = LoadedDocuments::edited(root)?;
    loaded.registry.toggle_pin(0);
    let before = Checkpoint::capture(&loaded.registry)?;
    assert_eq!(loaded.registry.restore_last_text(true)?, None);
    before.assert_unchanged(&loaded.registry)
}

fn verify_fresh_read_only_restore(root: &Path) -> TestResult {
    let path = write(root, "readonly.md", b"disk")?;
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&path, false)?;
    let old = active(&registry)?.clone();
    registry.force_close(0);
    assert_eq!(registry.restore_last_text(true)?, Some(Activation::Opened));
    let host = active(&registry)?.clone();
    assert!(!same_host(&old, &host));
    assert_fresh(&host, "disk", true);
    let before = host.state();
    let error = match edit(&host, "edit", ByteSelection::new(0, 0)) {
        Ok(()) => return Err("read-only document accepted edit".into()),
        Err(error) => error,
    };
    assert!(matches!(error, HostError::Editing(EditingError::ReadOnly)));
    assert_eq!(host.state(), before);
    assert_eq!(fs::read(&path)?, b"disk");
    Ok(())
}

fn verify_fresh_writable_restore(root: &Path) -> TestResult {
    let path = write(root, "writable.md", b"text")?;
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&path, true)?;
    let old = active(&registry)?.clone();
    registry.force_close(0);
    assert_eq!(registry.restore_last_text(false)?, Some(Activation::Opened));
    let host = active(&registry)?;
    assert!(!same_host(&old, host));
    assert_fresh(host, "text", false);
    assert!(!host.state().read_only);
    edit(host, "edit", ByteSelection::new(0, 0))?;
    assert!(host.state().dirty);
    assert_eq!(fs::read(&path)?, b"text");
    Ok(())
}

#[test]
fn empty_queue_and_fresh_read_only_writable_restore_contracts() -> TestResult {
    with_fs(|root| {
        assert_empty_queue_is_noop(root)?;
        verify_fresh_read_only_restore(root)?;
        verify_fresh_writable_restore(root)
    })
}

#[test]
fn dirty_closed_document_restores_as_fresh_disk_state_and_host() -> TestResult {
    with_fs(|root| {
        let path = write(root, "dirty.md", b"disk")?;
        let mut registry = TextDocumentRegistry::new();
        registry.activate_text(&path, false)?;
        let old = active(&registry)?.clone();
        edited_history(&old)?;
        let old_state = old.state();
        registry.toggle_pin(0);
        registry.force_close(0);
        assert_eq!(fs::read(&path)?, b"disk");
        assert_eq!(registry.restore_last_text(false)?, Some(Activation::Opened));
        assert!(!same_host(&old, active(&registry)?));
        assert_eq!(active(&registry)?.state().text, "disk");
        assert!(!active(&registry)?.state().dirty);
        assert_fresh(active(&registry)?, "disk", false);
        assert_eq!(old.state(), old_state);
        assert_eq!(fs::read(&path)?, b"disk");
        assert_eq!(registry.is_pinned(0), Some(true));
        Ok(())
    })
}

#[test]
fn deleted_loaded_file_reuses_dirty_host_and_duplicate_entries_pop_lifo() -> TestResult {
    super::reuse::verify_deleted_and_replaced_reuse()?;
    super::reuse::verify_duplicate_entries()
}
