use super::{FormatDocument, FormatPreparationKind, FormatSaveOutcome, fixture, fs, settings};
use crate::StorageError;

#[test]
fn external_change_keeps_candidate_dirty_and_explicit_save_retries_after_baseline_restore()
-> Result<(), Box<dyn std::error::Error>> {
    let (dir, path) = fixture("# Heading\ntext\n")?;
    let original = fs::read_to_string(&path)?;
    let mut document = FormatDocument::open(&path, false)?;
    fs::write(&path, "external\n")?;
    let result = document.format_and_save(&settings(dir.path(), true))?;
    assert!(matches!(
        result.save,
        FormatSaveOutcome::Failed(StorageError::ExternalChange { .. })
    ));
    assert_eq!(document.snapshot().text(), "# Heading\n\ntext\n");
    assert_eq!(document.saved_revision(), 1);
    assert!(document.is_dirty());
    assert_eq!(fs::read_to_string(&path)?, "external\n");
    fs::write(&path, original)?;
    document.save()?;
    assert_eq!(fs::read_to_string(path)?, document.snapshot().text());
    assert!(!document.is_dirty());
    Ok(())
}

#[test]
fn destination_directory_failure_keeps_candidate_dirty() -> Result<(), Box<dyn std::error::Error>> {
    let (dir, path) = fixture("# Heading\ntext\n")?;
    let mut document = FormatDocument::open(&path, false)?;
    fs::remove_file(&path)?;
    fs::create_dir(&path)?;
    let result = document.format_and_save(&settings(dir.path(), true))?;
    assert!(matches!(
        result.save,
        FormatSaveOutcome::Failed(StorageError::Io { .. })
    ));
    assert_eq!(document.snapshot().revision(), 2);
    assert_eq!(document.saved_revision(), 1);
    assert!(document.is_dirty());
    Ok(())
}

#[test]
fn noop_after_failed_format_does_not_retry_or_advance_saved_revision()
-> Result<(), Box<dyn std::error::Error>> {
    let (dir, path) = fixture("# Heading\ntext\n")?;
    let mut document = FormatDocument::open(&path, false)?;
    fs::write(&path, "external\n")?;
    let first = document.format_and_save(&settings(dir.path(), true))?;
    assert!(matches!(
        first.save,
        FormatSaveOutcome::Failed(StorageError::ExternalChange { .. })
    ));
    let after_failure = fs::read_to_string(&path)?;
    let second = document.format_and_save(&settings(dir.path(), true))?;
    assert_eq!(second.preparation.kind, FormatPreparationKind::Noop);
    assert!(matches!(second.save, FormatSaveOutcome::NotRequested));
    assert_eq!(fs::read_to_string(path)?, after_failure);
    assert_eq!(document.saved_revision(), 1);
    assert!(document.is_dirty());
    let disabled = document.format_and_save(&settings(dir.path(), false))?;
    assert!(matches!(disabled.save, FormatSaveOutcome::NotRequested));
    assert_eq!(document.saved_revision(), 1);
    assert!(document.is_dirty());
    Ok(())
}

#[test]
fn actual_readonly_file_keeps_formatted_buffer_without_changing_baseline()
-> Result<(), Box<dyn std::error::Error>> {
    let (dir, path) = fixture("# Heading\ntext\n")?;
    let original = fs::read_to_string(&path)?;
    let mut document = FormatDocument::open(&path, false)?;
    let permissions = fs::metadata(&path)?.permissions();
    let mut readonly = permissions.clone();
    readonly.set_readonly(true);
    fs::set_permissions(&path, readonly)?;
    let outcome = document.format_and_save(&settings(dir.path(), true));
    fs::set_permissions(&path, permissions)?;
    let outcome = outcome?;
    match outcome.save {
        FormatSaveOutcome::Failed(StorageError::Io { source, .. }) => {
            assert_eq!(source.kind(), std::io::ErrorKind::PermissionDenied);
        }
        other => return Err(format!("expected readonly write rejection, got {other:?}").into()),
    }
    assert_eq!(document.snapshot().text(), "# Heading\n\ntext\n");
    assert_eq!(fs::read_to_string(&path)?, original);
    assert_eq!(document.saved_revision(), 1);
    assert!(document.is_dirty());
    document.save()?;
    assert_eq!(fs::read_to_string(path)?, document.snapshot().text());
    assert!(!document.is_dirty());
    Ok(())
}
