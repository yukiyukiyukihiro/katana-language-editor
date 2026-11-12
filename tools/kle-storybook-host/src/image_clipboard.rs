use std::sync::Arc;

use image::ImageEncoder;

use crate::ClipboardError;

mod files;
pub(crate) use files::ImageFileTypes;
mod native;

#[derive(Debug)]
pub(crate) enum CapturedPaste {
    Text(String),
    Image(ClipboardImagePayload),
}

impl CapturedPaste {
    pub(crate) fn is_image(&self) -> bool {
        matches!(self, Self::Image(_))
    }

    pub(crate) fn image_probe(result: Result<Self, ClipboardError>) -> bool {
        /* WHY: 固定原本のhas_image_payloadは画像候補の取得失敗をfalseとして扱う。 */
        result.is_ok_and(|captured| captured.is_image())
    }

    pub(crate) fn image_read(
        result: Result<Self, ClipboardError>,
    ) -> Result<ClipboardImagePayload, ClipboardError> {
        match result? {
            Self::Text(_) => Err(payload_error("clipboard image disappeared after probe")),
            Self::Image(payload) => Ok(payload),
        }
    }

    pub(crate) fn capture(clipboard: &mut arboard::Clipboard) -> Result<Self, ClipboardError> {
        let mut errors = Vec::new();
        if let Some(payload) = capture_rgba(clipboard, &mut errors) {
            return Ok(Self::Image(payload));
        }
        if let Some(payload) = capture_files(clipboard, &mut errors) {
            return Ok(Self::Image(payload));
        }
        let (text, url_payload) = capture_text_image(clipboard, &mut errors);
        if let Some(payload) = url_payload {
            return Ok(Self::Image(payload));
        }
        match native::capture() {
            Ok(Some(payload)) => return Ok(Self::Image(payload)),
            Ok(None) => (),
            Err(error) => errors.push(error.to_string()),
        }
        finish(text, errors)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ClipboardImagePayload {
    pub(crate) bytes: Arc<[u8]>,
    pub(crate) extension: &'static str,
}

fn capture_text_image(
    clipboard: &mut arboard::Clipboard,
    errors: &mut Vec<String>,
) -> (
    Result<String, arboard::Error>,
    Option<ClipboardImagePayload>,
) {
    let text = clipboard.get_text();
    let Ok(value) = &text else {
        return (text, None);
    };
    match files::from_urls(value) {
        Ok(Some(payload)) => return (text, Some(payload)),
        Ok(None) => (),
        Err(error) => errors.push(error.to_string()),
    }
    (text, None)
}

fn capture_rgba(
    clipboard: &mut arboard::Clipboard,
    errors: &mut Vec<String>,
) -> Option<ClipboardImagePayload> {
    match clipboard.get_image() {
        Ok(image) => match rgba_to_png(image.width, image.height, &image.bytes) {
            Ok(payload) => return Some(payload),
            Err(error) => errors.push(error.to_string()),
        },
        Err(source) => record_backend_failure("RGBA", source, errors),
    }
    None
}

fn capture_files(
    clipboard: &mut arboard::Clipboard,
    errors: &mut Vec<String>,
) -> Option<ClipboardImagePayload> {
    match clipboard.get().file_list() {
        Ok(paths) => match files::from_paths(&paths) {
            Ok(Some(payload)) => return Some(payload),
            Ok(None) => (),
            Err(error) => errors.push(error.to_string()),
        },
        Err(source) => record_backend_failure("file list", source, errors),
    }
    None
}

fn record_backend_failure(label: &str, source: arboard::Error, errors: &mut Vec<String>) {
    match source {
        arboard::Error::ContentNotAvailable | arboard::Error::ClipboardNotSupported => (),
        _ => errors.push(format!("{label}: {source}")),
    }
}

fn finish(
    text: Result<String, arboard::Error>,
    errors: Vec<String>,
) -> Result<CapturedPaste, ClipboardError> {
    let text = text.map_err(|source| ClipboardError::Backend { source })?;
    if files::is_image_url_request(&text) {
        let message = if errors.is_empty() {
            "image file URLs contained no readable image".to_owned()
        } else {
            errors.join("; ")
        };
        return Err(payload_error(message));
    }
    /* WHY: 固定参照では画像候補が全て失敗しても通常テキストの貼付けを継続する。 */
    Ok(CapturedPaste::Text(text))
}

fn rgba_to_png(
    width: usize,
    height: usize,
    rgba: &[u8],
) -> Result<ClipboardImagePayload, ClipboardError> {
    const RGBA_CHANNELS: usize = 4;
    let expected_len = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(RGBA_CHANNELS))
        .ok_or_else(|| payload_error("clipboard image dimensions overflowed"))?;
    if width == 0 || height == 0 || rgba.len() != expected_len {
        return Err(payload_error(format!(
            "invalid clipboard image dimensions or length: {width}x{height}, expected {expected_len}, got {}",
            rgba.len()
        )));
    }
    let width = u32::try_from(width).map_err(|error| payload_error(error.to_string()))?;
    let height = u32::try_from(height).map_err(|error| payload_error(error.to_string()))?;
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(rgba, width, height, image::ExtendedColorType::Rgba8)
        .map_err(|error| payload_error(error.to_string()))?;
    Ok(ClipboardImagePayload {
        bytes: bytes.into(),
        extension: "png",
    })
}

fn payload_error(message: impl Into<String>) -> ClipboardError {
    ClipboardError::ImagePayload {
        message: message.into(),
    }
}

#[cfg(test)]
#[path = "image_clipboard/context_tests.rs"]
mod context_tests;
#[cfg(test)]
mod format_tests;
#[cfg(test)]
mod tests;
