use super::{StorageError, StorageState};
use std::{error::Error, fs};

#[test]
fn memory_rejects_save_and_prepare_never_writes() -> Result<(), Box<dyn Error>> {
    let mut state = StorageState::memory("initial");
    assert!(!state.can_save());
    assert!(matches!(
        state.prepare_save("changed"),
        Err(StorageError::Unconfigured)
    ));
    state.flush_save()?;
    assert_eq!(state.text(), "initial");
    Ok(())
}

#[test]
fn file_save_updates_baseline_and_pending_state() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, "initial")?;
    let mut state = StorageState::open(&path)?;
    assert_eq!(state.text(), "initial");
    assert!(!state.has_pending_save());
    state.prepare_save("saved")?;
    assert!(state.has_pending_save());
    assert_eq!(fs::read_to_string(&path)?, "initial");
    state.flush_save()?;
    assert_eq!(fs::read_to_string(&path)?, "saved");
    assert_eq!(state.text(), "saved");
    assert!(!state.has_pending_save());
    Ok(())
}

#[test]
fn external_change_is_rejected_without_advancing_baseline() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, "initial")?;
    let mut state = StorageState::open(&path)?;
    state.prepare_save("ours")?;
    fs::write(&path, "theirs")?;
    assert!(matches!(
        state.flush_save(),
        Err(StorageError::ExternalChange { .. })
    ));
    assert_eq!(state.text(), "initial");
    assert_ne!(state.text(), "ours");
    assert!(state.has_pending_save());
    assert_eq!(fs::read_to_string(&path)?, "theirs");
    Ok(())
}

#[test]
fn directory_replacement_fails_without_changing_baseline() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    let backup = directory.path().join("backup.md");
    fs::write(&path, "initial")?;
    let mut state = StorageState::open(&path)?;
    state.prepare_save("ours")?;
    fs::rename(&path, &backup)?;
    fs::create_dir(&path)?;
    assert!(matches!(state.flush_save(), Err(StorageError::Io { .. })));
    assert_eq!(state.text(), "initial");
    assert_ne!(state.text(), "ours");
    assert!(state.has_pending_save());
    assert_eq!(fs::read_to_string(&backup)?, "initial");
    Ok(())
}

#[test]
fn demo_reopen_preserves_existing_document() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let first = StorageState::demo(directory.path(), "first")?;
    assert_eq!(first.text(), "first");
    let reopened = StorageState::demo(directory.path(), "replacement")?;
    assert_eq!(reopened.text(), "first");
    assert_eq!(
        fs::read_to_string(directory.path().join("document.md"))?,
        "first"
    );
    Ok(())
}

#[test]
fn repeated_prepare_keeps_last_save_and_does_not_change_document() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, "initial")?;
    let mut state = StorageState::open(&path)?;
    state.prepare_save("first save")?;
    state.prepare_save("last save")?;
    assert_eq!(state.text(), "initial");
    assert!(state.has_pending_save());
    assert_eq!(fs::read_to_string(&path)?, "initial");
    state.flush_save()?;
    assert_eq!(fs::read_to_string(&path)?, "last save");
    assert_eq!(state.text(), "last save");
    assert!(!state.has_pending_save());
    Ok(())
}

#[test]
fn filesystem_readonly_refuses_replacement_and_keeps_original() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, "initial")?;
    let mut state = StorageState::open(&path)?;
    state.prepare_save("ours")?;
    let original = make_readonly(&path)?;
    let failure = state.flush_save();
    let contents = fs::read_to_string(&path);
    fs::set_permissions(&path, original)?;
    assert!(matches!(failure, Err(StorageError::Io { source, .. })
        if source.kind() == std::io::ErrorKind::PermissionDenied));
    assert_eq!(contents?, "initial");
    assert_eq!(state.text(), "initial");
    state.flush_save()?;
    assert_eq!(fs::read_to_string(&path)?, "ours");
    Ok(())
}

fn make_readonly(path: &std::path::Path) -> std::io::Result<fs::Permissions> {
    let original = fs::metadata(path)?.permissions();
    let mut readonly = original.clone();
    readonly.set_readonly(true);
    fs::set_permissions(path, readonly)?;
    Ok(original)
}

#[test]
fn file_kind_matches_fixed_markdown_extensions() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    for (name, expected) in [("a.md", true), ("b.MARKDOWN", true), ("c.txt", false)] {
        let path = directory.path().join(name);
        fs::write(&path, "text")?;
        assert_eq!(StorageState::open(&path)?.is_markdown_file(), expected);
    }
    assert!(!StorageState::memory("# text").is_markdown_file());
    Ok(())
}
