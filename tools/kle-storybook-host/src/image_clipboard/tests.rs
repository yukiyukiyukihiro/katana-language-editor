use std::path::PathBuf;

use super::{CapturedPaste, files, finish};
use crate::{ClipboardError, clipboard::ClipboardState};

const RAW_FILE_BYTES: &[u8] = b"original image bytes are not transcoded";
const SECOND_FILE_BYTES: &[u8] = b"second supported image";
const PENDING_TEXT: &str = "queued clipboard value";

#[test]
fn pending_text_paste_does_not_initialize_the_native_backend() -> Result<(), ClipboardError> {
    let mut state = ClipboardState::system();
    state.prepare_write(PENDING_TEXT.to_owned())?;
    let mut cloned = state.clone();
    assert!(matches!(state.read_paste()?, CapturedPaste::Text(text) if text == PENDING_TEXT));
    assert!(matches!(cloned.read_paste()?, CapturedPaste::Text(text) if text == PENDING_TEXT));
    assert!(state.backend_is_uninitialized());
    assert!(cloned.backend_is_uninitialized());
    assert!(state.has_pending_write());
    Ok(())
}

#[test]
fn disabled_paste_returns_unconfigured_without_native_access() {
    let mut state = ClipboardState::disabled();
    assert!(matches!(
        state.read_paste(),
        Err(ClipboardError::Unconfigured)
    ));
    assert!(state.backend_is_uninitialized());
}

#[test]
fn file_list_preserves_first_supported_raw_payload() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::TempDir::new()?;
    let first = directory.path().join("first.JPEG");
    let second = directory.path().join("second.png");
    std::fs::write(&first, RAW_FILE_BYTES)?;
    std::fs::write(&second, SECOND_FILE_BYTES)?;
    let paths = [directory.path().join("notes.txt"), first.clone(), second];
    let payload = files::from_paths(&paths)?.ok_or("missing file payload")?;
    assert_eq!(payload.extension, "jpeg");
    assert_eq!(payload.bytes.as_ref(), RAW_FILE_BYTES);
    assert_eq!(std::fs::read(first)?, RAW_FILE_BYTES);
    Ok(())
}

#[test]
fn first_missing_file_does_not_select_second() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::TempDir::new()?;
    let missing = directory.path().join("missing.png");
    let second = directory.path().join("second.jpg");
    std::fs::write(&second, SECOND_FILE_BYTES)?;
    assert!(matches!(
        files::from_paths(&[missing, second]),
        Err(ClipboardError::ImagePayload { .. })
    ));
    Ok(())
}

#[test]
fn file_url_reads_real_file_with_spaces() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::TempDir::new()?;
    let path = directory.path().join("clipboard image.GIF");
    std::fs::write(&path, RAW_FILE_BYTES)?;
    let encoded = path.to_string_lossy().replace(' ', "%20");
    let text = format!("plain text\n  file://localhost{encoded}  \n");
    let payload = files::from_urls(&text)?.ok_or("missing URL payload")?;
    assert_eq!(payload.extension, "gif");
    assert_eq!(payload.bytes.as_ref(), RAW_FILE_BYTES);
    assert!(!files::is_image_url_request(&text));
    Ok(())
}

#[test]
fn first_missing_url_does_not_select_second() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::TempDir::new()?;
    let missing = directory.path().join("missing.webp");
    let second = directory.path().join("second.bmp");
    std::fs::write(&second, SECOND_FILE_BYTES)?;
    let text = format!("file://{}\nfile://{}", missing.display(), second.display());
    assert_eq!(files::first_image_url(&text), Some(missing));
    assert!(matches!(
        files::from_urls(&text),
        Err(ClipboardError::ImagePayload { .. })
    ));
    Ok(())
}

#[test]
fn unsupported_files_are_not_image_payloads() -> Result<(), ClipboardError> {
    assert!(files::from_paths(&[PathBuf::from("notes.txt")])?.is_none());
    assert!(files::from_urls("https://example.test/image.png")?.is_none());
    Ok(())
}

#[test]
fn text_only_finishes_as_text() -> Result<(), ClipboardError> {
    assert!(matches!(
        finish(Ok(PENDING_TEXT.to_owned()), Vec::new())?,
        CapturedPaste::Text(text) if text == PENDING_TEXT
    ));
    Ok(())
}

#[test]
fn all_image_urls_cannot_silently_become_text() {
    let result = finish(Ok("file:///missing.png".to_owned()), Vec::new());
    assert!(matches!(result, Err(ClipboardError::ImagePayload { .. })));
}

#[test]
fn image_candidate_failure_preserves_ordinary_text() -> Result<(), ClipboardError> {
    let result = finish(
        Ok(PENDING_TEXT.to_owned()),
        vec!["RGBA encode failed".to_owned()],
    );
    assert!(matches!(result?, CapturedPaste::Text(text) if text == PENDING_TEXT));
    Ok(())
}

#[test]
fn malformed_forced_url_retains_image_failure_diagnostics() {
    const URL_FAILURE: &str = "image file /tmp/%broken.png: file not found";
    let result = finish(
        Ok("file:///tmp/%broken.png".to_owned()),
        vec![URL_FAILURE.to_owned()],
    );
    assert!(matches!(
        result,
        Err(ClipboardError::ImagePayload { message }) if message.contains(URL_FAILURE)
    ));
}

#[test]
fn text_backend_failure_retains_its_typed_source() {
    let result = finish(
        Err(arboard::Error::ClipboardOccupied),
        vec!["RGBA encode failed".to_owned()],
    );
    assert!(matches!(
        result,
        Err(ClipboardError::Backend {
            source: arboard::Error::ClipboardOccupied
        })
    ));
}

#[test]
fn forced_image_url_aggregates_all_candidate_failures() {
    const RGBA_FAILURE: &str = "RGBA conversion failed";
    const URL_FAILURE: &str = "image URL file read failed";
    let result = finish(
        Ok("file:///missing.png\nfile:///missing.jpeg".to_owned()),
        vec![RGBA_FAILURE.to_owned(), URL_FAILURE.to_owned()],
    );
    assert!(matches!(
        result,
        Err(ClipboardError::ImagePayload { message })
            if message.contains(RGBA_FAILURE) && message.contains(URL_FAILURE)
    ));
}

#[test]
fn failed_mixed_image_url_candidate_preserves_original_text() -> Result<(), ClipboardError> {
    const MIXED_TEXT: &str = "ordinary text\nfile:///missing.png";
    let result = finish(
        Ok(MIXED_TEXT.to_owned()),
        vec!["image URL file read failed".to_owned()],
    )?;
    assert!(matches!(result, CapturedPaste::Text(text) if text == MIXED_TEXT));
    Ok(())
}
