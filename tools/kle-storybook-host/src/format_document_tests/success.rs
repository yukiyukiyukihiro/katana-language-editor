use super::{FormatConfigOrigin, FormatDocument, FormatSaveOutcome, fixture, fs, settings};
use katana_language_editor::editing::ByteSelection;

#[test]
fn format_result_retains_config_origin_and_rejected_config()
-> Result<(), Box<dyn std::error::Error>> {
    let (dir, path) = fixture("# Heading\ntext\n")?;
    fs::write(dir.path().join(".markdownlint.json"), "invalid")?;
    let mut document = FormatDocument::open(&path, false)?;
    let result = document.format_and_save(&settings(dir.path(), true))?;
    assert_eq!(
        result.preparation.origin,
        FormatConfigOrigin::BundledDefault
    );
    assert!(result.preparation.rejected.is_some());
    assert!(matches!(result.save, FormatSaveOutcome::Saved));
    Ok(())
}

#[test]
fn invalid_utf8_selection_preserves_document_and_disk() -> Result<(), Box<dyn std::error::Error>> {
    let (_dir, path) = fixture("見出し⭐️\n")?;
    let mut document = FormatDocument::open(&path, false)?;
    let before = document.snapshot().clone();
    assert!(document.move_selection(ByteSelection::new(1, 0)).is_err());
    assert_eq!(document.snapshot(), &before);
    assert_eq!(fs::read_to_string(path)?, before.text());
    assert!(!document.is_dirty());
    Ok(())
}
