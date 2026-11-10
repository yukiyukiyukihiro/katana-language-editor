use super::{CapturedPaste, ClipboardImagePayload};
use crate::ClipboardError;
use std::sync::Arc;

#[test]
fn pure_context_classification_distinguishes_text_and_image() {
    let text = CapturedPaste::Text("ordinary text".into());
    let image = CapturedPaste::Image(ClipboardImagePayload {
        bytes: Arc::from(&b"png bytes"[..]),
        extension: "png",
    });
    assert!(!text.is_image());
    assert!(image.is_image());
}

#[test]
fn failed_probe_is_false_but_failed_dedicated_read_keeps_its_error() {
    let probe_error = ClipboardError::ImagePayload {
        message: "candidate unavailable".into(),
    };
    assert!(!CapturedPaste::image_probe(Err(probe_error)));

    let read_error = ClipboardError::ImagePayload {
        message: "candidate unavailable".into(),
    };
    assert!(matches!(
        CapturedPaste::image_read(Err(read_error)),
        Err(ClipboardError::ImagePayload { message }) if message == "candidate unavailable"
    ));
    assert!(matches!(
        CapturedPaste::image_read(Ok(CapturedPaste::Text("changed".into()))),
        Err(ClipboardError::ImagePayload { .. })
    ));
}

#[test]
fn dedicated_read_preserves_image_payload() -> Result<(), ClipboardError> {
    let captured = CapturedPaste::Image(ClipboardImagePayload {
        bytes: Arc::from(&b"png bytes"[..]),
        extension: "png",
    });
    let payload = CapturedPaste::image_read(Ok(captured))?;
    assert_eq!(payload.bytes.as_ref(), b"png bytes");
    assert_eq!(payload.extension, "png");
    Ok(())
}
