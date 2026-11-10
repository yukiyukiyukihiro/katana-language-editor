use super::{FormatPreparationError, FormatPreparationKind};
use crate::{FormatConfigOrigin, FormatSettings};
use katana_language_editor::editing::{ByteSelection, DocumentSnapshot, EditingError};
use std::collections::BTreeSet;
use std::fs;

#[path = "format_preparation_tests_stale.rs"]
mod stale;

fn settings(root: &std::path::Path) -> FormatSettings {
    FormatSettings {
        enabled: true,
        workspace_local: true,
        workspace_root: Some(root.to_path_buf()),
        global_config_file: root.join("global.json"),
        ignored_rules: BTreeSet::new(),
    }
}

fn snapshot(
    text: &str,
    selection: ByteSelection,
    revision: u64,
    read_only: bool,
) -> Result<DocumentSnapshot, EditingError> {
    DocumentSnapshot::new(text, selection, revision, read_only)
}

#[test]
fn filesystem_config_prepares_unicode_format_without_mutating_source()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let config = dir.path().join(".markdownlint.json");
    fs::write(&config, "{}")?;
    let input = "# 見出し\n本文⭐️\n";
    let before = snapshot(input, ByteSelection::new(24, 12), 7, false)?;

    let result = settings(dir.path()).prepare(&before)?;

    assert_eq!(result.kind, FormatPreparationKind::Changed);
    assert_eq!(result.origin, FormatConfigOrigin::File(config));
    assert!(result.rejected.is_none());
    assert_eq!(result.formatting.content(), "# 見出し\n\n本文⭐️\n");
    let after = result
        .candidate_for(&before)?
        .ok_or("changed result lacked snapshot")?;
    assert_eq!(after.text(), "# 見出し\n\n本文⭐️\n");
    assert_eq!(after.selection(), ByteSelection::new(22, 12));
    assert_eq!(after.revision(), 8);
    assert_eq!(before.text(), input);
    assert_eq!(before.selection(), ByteSelection::new(24, 12));
    assert_eq!(before.revision(), 7);
    Ok(())
}

#[test]
fn unchanged_document_is_noop_even_at_max_revision() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    fs::write(dir.path().join(".markdownlint.json"), "{}")?;
    let before = snapshot("plain\n", ByteSelection::new(2, 1), u64::MAX, false)?;

    let result = settings(dir.path()).prepare(&before)?;

    assert_eq!(result.kind, FormatPreparationKind::Noop);
    let after = result
        .candidate_for(&before)?
        .ok_or("noop lacked snapshot")?;
    assert_eq!(after.text(), "plain\n");
    assert_eq!(after.selection(), ByteSelection::new(2, 1));
    assert_eq!(after.revision(), u64::MAX);
    Ok(())
}

#[test]
fn disabled_preparation_has_no_candidate_and_keeps_disabled_origin()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    fs::write(dir.path().join(".markdownlint.json"), "not read")?;
    let mut input = settings(dir.path());
    input.enabled = false;
    let before = snapshot("# heading\n", ByteSelection::new(0, 0), 4, false)?;

    let result = input.prepare(&before)?;

    assert_eq!(result.kind, FormatPreparationKind::Disabled);
    assert_eq!(result.origin, FormatConfigOrigin::Disabled);
    assert!(result.candidate_for(&before)?.is_none());
    assert_eq!(result.formatting.content(), before.text());
    Ok(())
}

#[test]
fn readonly_is_rejected_before_a_prepared_result_exists() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    let mut input = settings(dir.path());
    input.enabled = false;
    let before = snapshot("plain\n", ByteSelection::new(0, 0), 4, true)?;

    let error = match input.prepare(&before) {
        Err(error) => error,
        Ok(_) => {
            return Err(std::io::Error::other("readonly preparation returned success").into());
        }
    };

    assert!(matches!(
        error,
        FormatPreparationError::Formatting(
            katana_language_editor::markdown::MarkdownFormattingError::Editing(
                EditingError::ReadOnly
            )
        )
    ));
    assert_eq!(before.text(), "plain\n");
    assert_eq!(before.revision(), 4);
    Ok(())
}

#[test]
fn revision_overflow_returns_error_without_changing_source()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    fs::write(dir.path().join(".markdownlint.json"), "{}")?;
    let input = "# heading\nbody\n";
    let before = snapshot(input, ByteSelection::new(0, 0), u64::MAX, false)?;

    let error = match settings(dir.path()).prepare(&before) {
        Err(error) => error,
        Ok(_) => {
            return Err(std::io::Error::other("revision overflow returned success").into());
        }
    };

    assert!(matches!(
        error,
        FormatPreparationError::Editing(EditingError::RevisionOverflow)
    ));
    assert_eq!(before.text(), input);
    assert_eq!(before.revision(), u64::MAX);
    assert_eq!(before.selection(), ByteSelection::new(0, 0));
    Ok(())
}

#[test]
fn rejected_file_error_is_retained_with_the_selected_path() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    let selected = dir.path().join(".markdownlint.json");
    fs::write(&selected, "{")?;

    let before = snapshot("plain\n", ByteSelection::new(0, 0), 0, false)?;
    let result = settings(dir.path()).prepare(&before)?;

    assert_eq!(result.origin, FormatConfigOrigin::BundledDefault);
    let rejected = result.rejected.ok_or("rejected config error was lost")?;
    assert_eq!(rejected.path, selected);
    assert!(!rejected.error.to_string().is_empty());
    Ok(())
}
