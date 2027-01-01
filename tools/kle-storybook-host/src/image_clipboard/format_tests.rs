use std::path::{Path, PathBuf};

use super::{files, native, rgba_to_png};
use crate::ClipboardError;

const PIXEL_WIDTH: usize = 1;
const PIXEL_HEIGHT: usize = 1;
const RED_RGBA: &[u8] = &[255, 0, 0, 255];
const DOUBLE_WIDTH: usize = 2;
const EMPTY_DIMENSION: usize = 0;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const INVALID_NATIVE_BYTES: &[u8] = b"unconvertible clipboard image";
const FIXTURE_WIDTH: u32 = 2;
const FIXTURE_HEIGHT: u32 = 2;
const RGBA_CHANNELS: usize = 4;
const ALPHA_CHANNEL: usize = 3;
const EXACT_CHANNEL_BOUND: u8 = 0;
const JPEG_RGB_ROUNDING_BOUND: u8 = 2;
const TIFF_EXPECTED_RGBA: &[u8] = &[
    255, 0, 0, 17, 0, 255, 0, 51, 0, 0, 255, 123, 255, 255, 255, 255,
];
const JPEG_EXPECTED_RGBA: &[u8] = &[
    254, 0, 0, 255, 0, 255, 1, 255, 0, 0, 254, 255, 255, 255, 255, 255,
];

#[test]
fn rgba_png_roundtrip_preserves_dimensions_and_channels() -> Result<(), Box<dyn std::error::Error>>
{
    let payload = rgba_to_png(PIXEL_WIDTH, PIXEL_HEIGHT, RED_RGBA)?;
    assert_eq!(payload.extension, "png");
    assert!(payload.bytes.starts_with(PNG_SIGNATURE));
    let decoded = image::load_from_memory_with_format(&payload.bytes, image::ImageFormat::Png)?;
    assert_eq!(usize::try_from(decoded.width())?, PIXEL_WIDTH);
    assert_eq!(usize::try_from(decoded.height())?, PIXEL_HEIGHT);
    assert_eq!(decoded.into_rgba8().as_raw(), RED_RGBA);
    Ok(())
}

#[test]
fn rgba_rejects_mismatch_empty_and_overflow() {
    for (width, height, bytes) in [
        (DOUBLE_WIDTH, PIXEL_HEIGHT, RED_RGBA),
        (EMPTY_DIMENSION, PIXEL_HEIGHT, &[][..]),
        (usize::MAX, DOUBLE_WIDTH, &[][..]),
    ] {
        assert!(matches!(
            rgba_to_png(width, height, bytes),
            Err(ClipboardError::ImagePayload { .. })
        ));
    }
}

#[test]
fn extension_selection_matches_supported_formats() {
    for (file, expected) in [
        ("image.PNG", Some("png")),
        ("image.JpG", Some("jpg")),
        ("image.JPEG", Some("jpeg")),
        ("image.GIF", Some("gif")),
        ("image.WEBP", Some("webp")),
        ("image.BMP", Some("bmp")),
        ("image.tiff", None),
        ("image.txt", None),
        ("no-extension", None),
    ] {
        assert_eq!(files::ImageFileTypes::extension(Path::new(file)), expected);
    }
}

#[test]
fn url_selection_trims_decodes_and_ignores_non_images() {
    let text = "\n file:///tmp/notes.txt \n file://localhost/tmp/my%20image.PNG \nfile:///next.jpg";
    assert_eq!(
        files::first_image_url(text),
        Some(PathBuf::from("/tmp/my image.PNG"))
    );
    assert_eq!(
        files::first_image_url("file:///tmp/%FF.png"),
        Some(PathBuf::from("/tmp/\u{fffd}.png"))
    );
    assert_eq!(
        files::first_image_url("file:///tmp/%broken.png"),
        Some(PathBuf::from("/tmp/%broken.png"))
    );
}

#[test]
fn explicit_image_request_requires_all_nonempty_lines() {
    for (text, expected) in [
        ("\n file:///one.png \n file://localhost/two.JPEG\n", true),
        ("", false),
        (" \n\t", false),
        ("plain\nfile:///one.png", false),
        ("file:///one.png\nfile:///notes.txt", false),
        ("https://example.test/one.png", false),
    ] {
        assert_eq!(files::is_image_url_request(text), expected);
    }
}

#[test]
fn native_png_preserves_bytes() -> Result<(), ClipboardError> {
    let source = rgba_to_png(PIXEL_WIDTH, PIXEL_HEIGHT, RED_RGBA)?;
    let normalized = native::normalize(source.bytes.to_vec(), native::NativeFormat::Png)?;
    assert_eq!(normalized.bytes, source.bytes);
    assert_eq!(normalized.extension, "png");
    Ok(())
}

#[test]
fn native_jpeg_failed_conversion_keeps_original_jpeg() -> Result<(), ClipboardError> {
    let payload = native::normalize(INVALID_NATIVE_BYTES.to_vec(), native::NativeFormat::Jpeg)?;
    assert_eq!(payload.extension, "jpg");
    assert_eq!(payload.bytes.as_ref(), INVALID_NATIVE_BYTES);
    Ok(())
}

#[test]
fn native_tiff_failed_conversion_is_not_labelled_png() {
    assert!(matches!(
        native::normalize(INVALID_NATIVE_BYTES.to_vec(), native::NativeFormat::Tiff),
        Err(ClipboardError::ImagePayload { .. })
    ));
}

#[test]
fn empty_native_formats_are_rejected() {
    for format in [
        native::NativeFormat::Png,
        native::NativeFormat::Jpeg,
        native::NativeFormat::Tiff,
    ] {
        assert!(matches!(
            native::normalize(Vec::new(), format),
            Err(ClipboardError::ImagePayload { .. })
        ));
    }
}

#[test]
fn native_jpeg_and_tiff_convert_to_actual_png() -> Result<(), Box<dyn std::error::Error>> {
    /* WHY: Pillow独立生成fixtureと固定期待値を使い、製品側codecから期待値を逆算しない。 */
    assert_fixture_png(
        include_bytes!("fixtures/colors.jpg"),
        native::NativeFormat::Jpeg,
        JPEG_EXPECTED_RGBA,
        JPEG_RGB_ROUNDING_BOUND,
    )?;
    assert_fixture_png(
        include_bytes!("fixtures/colors.tiff"),
        native::NativeFormat::Tiff,
        TIFF_EXPECTED_RGBA,
        EXACT_CHANNEL_BOUND,
    )?;
    Ok(())
}

fn assert_fixture_png(
    source: &[u8],
    format: native::NativeFormat,
    expected: &[u8],
    rgb_bound: u8,
) -> Result<(), Box<dyn std::error::Error>> {
    let payload = native::normalize(source.to_vec(), format)?;
    assert_eq!(payload.extension, "png");
    assert!(payload.bytes.starts_with(PNG_SIGNATURE));
    let decoded = image::load_from_memory_with_format(&payload.bytes, image::ImageFormat::Png)?;
    assert_eq!(decoded.width(), FIXTURE_WIDTH);
    assert_eq!(decoded.height(), FIXTURE_HEIGHT);
    assert_rgba_channels(decoded.into_rgba8().as_raw(), expected, rgb_bound);
    Ok(())
}

fn assert_rgba_channels(actual: &[u8], expected: &[u8], rgb_bound: u8) {
    assert_eq!(actual.len(), expected.len());
    /* WHY: JPEGの独立decodeとの差はRGBの丸め2以内だけ許し、alphaとTIFFは完全一致にする。 */
    for (channel, (&actual, &expected)) in actual.iter().zip(expected).enumerate() {
        let bound = if channel % RGBA_CHANNELS == ALPHA_CHANNEL {
            EXACT_CHANNEL_BOUND
        } else {
            rgb_bound
        };
        assert!(
            actual.abs_diff(expected) <= bound,
            "channel {channel}: {actual} != {expected} (bound {bound})"
        );
    }
}
