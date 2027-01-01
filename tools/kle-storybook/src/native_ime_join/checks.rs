use super::io::{invalid, sha256};
use super::schema::{TranscriptEvent, WindowEvent, WindowInput};
use crate::window::EXPECTED_NATIVE_IME_COMMIT;
use image::{ImageFormat, ImageReader, Limits};
use std::io::{self, Cursor};

const MAX_IMAGE_SIDE: u32 = 4096;
const MAX_IMAGE_ALLOCATION: u64 = 96 * 1024 * 1024;

pub(super) fn check_events(input: &WindowInput, expected: &[TranscriptEvent]) -> io::Result<u64> {
    let mut transcript = expected.iter();
    let mut frame = None;
    for batch in &input.batches {
        if batch.events.is_empty() || frame.is_some_and(|last| last >= batch.frame) {
            return Err(invalid("invalid window batch order"));
        }
        frame = Some(batch.frame);
        for event in &batch.events {
            check_event(event, transcript.next())?;
        }
    }
    if transcript.next().is_some()
        || !input.saw_preedit
        || input.committed != EXPECTED_NATIVE_IME_COMMIT
    {
        return Err(invalid("incomplete IME transcript"));
    }
    check_commit(expected)?;
    frame.ok_or_else(|| invalid("missing window commit frame"))
}

fn check_event(actual: &WindowEvent, expected: Option<&TranscriptEvent>) -> io::Result<()> {
    let Some(expected) = expected else {
        return Err(invalid("unexpected window input event"));
    };
    let binding = match actual {
        WindowEvent::Preedit(text) => ("preedit", text.as_str()),
        WindowEvent::Commit(text) => ("commit", text.as_str()),
        WindowEvent::AlternateTextPath => {
            return Err(invalid("alternate text input cannot attest IME"));
        }
    };
    if binding != (expected.kind.as_str(), expected.text.as_str()) || expected.text.is_empty() {
        return Err(invalid("IME event order or text mismatch"));
    }
    Ok(())
}

fn check_commit(events: &[TranscriptEvent]) -> io::Result<()> {
    let mut saw_preedit = false;
    let mut remaining = EXPECTED_NATIVE_IME_COMMIT;
    let mut previous_sequence = 0;
    for event in events {
        if event.sequence <= previous_sequence {
            return Err(invalid("OS IME event sequence is not strictly increasing"));
        }
        previous_sequence = event.sequence;
        match event.kind.as_str() {
            "preedit" if !remaining.is_empty() => saw_preedit = true,
            "commit" if saw_preedit => {
                remaining = remaining
                    .strip_prefix(&event.text)
                    .ok_or_else(|| invalid("IME commit differs from the fixture"))?;
            }
            _ => return Err(invalid("unexpected order of IME preedit and commit")),
        }
    }
    if !remaining.is_empty() {
        return Err(invalid("IME transcript did not commit the entire fixture"));
    }
    Ok(())
}

pub(super) fn basename(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

pub(super) struct PngPixels {
    pub(super) rgba: image::RgbaImage,
    pub(super) sha256: String,
}

pub(super) fn png_pixels(bytes: &[u8]) -> Result<PngPixels, image::ImageError> {
    let mut reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_SIDE);
    limits.max_image_height = Some(MAX_IMAGE_SIDE);
    limits.max_alloc = Some(MAX_IMAGE_ALLOCATION);
    reader.limits(limits);
    let rgba = reader.decode()?.into_rgba8();
    Ok(PngPixels {
        sha256: sha256(rgba.as_raw()),
        rgba,
    })
}
