use super::super::{TestResult, TextDocumentRegistry, edit, history, with_fs, write};
use super::four_documents;
use crate::text_document_registry::tests::explicit_text;
use katana_language_editor::editing::ByteSelection;
use std::fs;

const READONLY_DOCUMENT_SLOT: usize = 3;
const DELETED_DOCUMENT_SLOT: usize = 3;
const DIRTY_SELECTION_START: usize = 6;
const REDO_SELECTION_END: usize = 5;

#[test]
fn invalid_indices_preserve_full_dirty_readonly_checkpoint() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = four_documents(root, Some(READONLY_DOCUMENT_SLOT))?;
        prepare_dirty_history(&registry)?;
        registry.activate_text(&paths[READONLY_DOCUMENT_SLOT], true)?;
        let checkpoint = super::super::checkpoint::Checkpoint::capture(&registry)?;
        for index in [4, usize::MAX] {
            assert_eq!(registry.force_close(index), None);
            checkpoint.assert_unchanged(&registry)?;
        }
        Ok(())
    })
}

fn prepare_dirty_history(registry: &TextDocumentRegistry) -> TestResult {
    let host = explicit_text(&registry.records[0])?;
    edit(
        host,
        "A-edited",
        ByteSelection::new(DIRTY_SELECTION_START, 2),
    )?;
    edit(host, "A-redo", ByteSelection::new(2, REDO_SELECTION_END))?;
    history(host, false)?;
    Ok(())
}

#[test]
fn empty_last_deleted_file_and_raw_alias_are_supported() -> TestResult {
    with_fs(|root| {
        assert_empty_and_last(root)?;
        assert_deleted_loaded_file(root)?;
        assert_raw_alias(root)
    })
}

fn assert_empty_and_last(root: &std::path::Path) -> TestResult {
    let mut empty = TextDocumentRegistry::new();
    assert_eq!(empty.force_close(0), None);
    let only = write(root, "only.md", b"only")?;
    empty.activate_text(&only, false)?;
    assert_eq!(empty.force_close(0), Some(only));
    assert_eq!(empty.open_count(), 0);
    assert_eq!(empty.active_path(), None);
    Ok(())
}

fn assert_deleted_loaded_file(root: &std::path::Path) -> TestResult {
    let (mut registry, paths) = four_documents(root, None)?;
    fs::remove_file(&paths[DELETED_DOCUMENT_SLOT])?;
    assert_eq!(
        registry.force_close(DELETED_DOCUMENT_SLOT),
        Some(paths[DELETED_DOCUMENT_SLOT].clone())
    );
    Ok(())
}

fn assert_raw_alias(root: &std::path::Path) -> TestResult {
    let nested = root.join("nested");
    fs::create_dir(&nested)?;
    let canonical = root.join("alias.md");
    fs::write(&canonical, b"alias")?;
    let alias = nested.join("..").join("alias.md");
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&alias, false)?;
    let removed = registry.force_close(0).ok_or("valid alias index")?;
    assert_eq!(removed.as_os_str(), alias.as_os_str());
    Ok(())
}
