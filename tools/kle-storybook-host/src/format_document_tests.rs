use super::{FormatDocument, FormatDocumentSaveError};
use crate::{FormatConfigOrigin, FormatPreparationKind, FormatSaveOutcome, FormatSettings};
use katana_language_editor::editing::ByteSelection;
use std::{collections::BTreeSet, fs};

#[path = "format_document_tests/failures.rs"]
mod failures;
#[path = "format_document_tests/success.rs"]
mod success;

fn settings(root: &std::path::Path, enabled: bool) -> FormatSettings {
    FormatSettings {
        enabled,
        workspace_local: true,
        workspace_root: Some(root.to_path_buf()),
        global_config_file: root.join("global.json"),
        ignored_rules: BTreeSet::new(),
    }
}

fn fixture(
    text: &str,
) -> Result<(tempfile::TempDir, std::path::PathBuf), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("document.md");
    fs::write(&path, text)?;
    fs::write(dir.path().join(".markdownlint.json"), "{}")?;
    Ok((dir, path))
}

#[test]
fn open_owns_real_file_snapshot_at_initial_revision() -> Result<(), Box<dyn std::error::Error>> {
    let (_dir, path) = fixture("plain\n")?;
    let document = FormatDocument::open(&path, false)?;
    assert_eq!(document.snapshot().revision(), 1);
    assert_eq!(document.saved_revision(), 1);
    assert!(!document.is_dirty());
    assert_eq!(document.snapshot().text(), "plain\n");
    Ok(())
}

#[test]
fn changed_format_persists_candidate_before_marking_clean() -> Result<(), Box<dyn std::error::Error>>
{
    let (dir, path) = fixture("# 見出し\r\n本文⭐️\r\n")?;
    let mut document = FormatDocument::open(&path, false)?;
    document.move_selection(ByteSelection::new("# 見出し\r\n本文⭐️".len(), 0))?;
    let result = document.format_and_save(&settings(dir.path(), true))?;
    assert_eq!(result.preparation.kind, FormatPreparationKind::Changed);
    assert!(matches!(result.save, FormatSaveOutcome::Saved));
    assert_eq!(document.snapshot().text(), "# 見出し\n\r\n本文⭐️\r\n");
    assert_eq!(
        document.snapshot().selection(),
        ByteSelection::new("# 見出し\n\r\n本文⭐".len(), 0)
    );
    assert_eq!(fs::read_to_string(path)?, document.snapshot().text());
    assert_eq!(document.snapshot().revision(), 2);
    assert_eq!(document.saved_revision(), 2);
    assert!(!document.is_dirty());
    Ok(())
}

#[test]
fn disabled_and_noop_do_not_write_externally_changed_file() -> Result<(), Box<dyn std::error::Error>>
{
    let (dir, path) = fixture("plain\n")?;
    let mut document = FormatDocument::open(&path, false)?;
    fs::write(&path, "external\n")?;
    let disabled = document.format_and_save(&settings(dir.path(), false))?;
    assert!(matches!(disabled.save, FormatSaveOutcome::NotRequested));
    let noop = document.format_and_save(&settings(dir.path(), true))?;
    assert_eq!(noop.preparation.kind, FormatPreparationKind::Noop);
    assert!(matches!(noop.save, FormatSaveOutcome::NotRequested));
    assert_eq!(fs::read_to_string(path)?, "external\n");
    Ok(())
}

#[test]
fn readonly_format_and_explicit_save_do_not_mutate_file() -> Result<(), Box<dyn std::error::Error>>
{
    let (dir, path) = fixture("# Heading\ntext\n")?;
    let original = fs::read_to_string(&path)?;
    let mut document = FormatDocument::open(&path, true)?;
    let before = document.snapshot().clone();
    assert!(matches!(
        document.format_and_save(&settings(dir.path(), true)),
        Err(crate::FormatDocumentError::Preparation(
            crate::FormatPreparationError::Formatting(
                katana_language_editor::markdown::MarkdownFormattingError::Editing(
                    katana_language_editor::editing::EditingError::ReadOnly
                )
            )
        ))
    ));
    assert_eq!(document.snapshot(), &before);
    assert!(matches!(
        document.save(),
        Err(FormatDocumentSaveError::Editing(_))
    ));
    assert_eq!(fs::read_to_string(path)?, original);
    Ok(())
}
