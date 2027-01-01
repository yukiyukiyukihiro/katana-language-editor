use super::ClipboardImagePayload;
use crate::ClipboardError;

#[cfg(any(target_os = "macos", test))]
#[derive(Clone, Copy)]
pub(super) enum NativeFormat {
    Png,
    Jpeg,
    Tiff,
}

#[cfg(any(target_os = "macos", test))]
pub(super) fn normalize(
    bytes: Vec<u8>,
    format: NativeFormat,
) -> Result<ClipboardImagePayload, ClipboardError> {
    if bytes.is_empty() {
        return Err(super::payload_error("empty native clipboard image"));
    }
    if matches!(format, NativeFormat::Png) {
        return Ok(ClipboardImagePayload {
            bytes: bytes.into(),
            extension: "png",
        });
    }
    match (convert_to_png(&bytes, format), format) {
        (Ok(payload), _) => Ok(payload),
        (Err(_), NativeFormat::Jpeg) => Ok(ClipboardImagePayload {
            bytes: bytes.into(),
            extension: "jpg",
        }),
        (Err(error), _) => Err(error),
    }
}

#[cfg(any(target_os = "macos", test))]
fn convert_to_png(
    bytes: &[u8],
    format: NativeFormat,
) -> Result<ClipboardImagePayload, ClipboardError> {
    use super::{payload_error, rgba_to_png};

    let image_format = match format {
        NativeFormat::Png => image::ImageFormat::Png,
        NativeFormat::Jpeg => image::ImageFormat::Jpeg,
        NativeFormat::Tiff => image::ImageFormat::Tiff,
    };
    let rgba = image::load_from_memory_with_format(bytes, image_format)
        .map_err(|error| payload_error(error.to_string()))?
        .into_rgba8();
    let width = usize::try_from(rgba.width()).map_err(|error| payload_error(error.to_string()))?;
    let height =
        usize::try_from(rgba.height()).map_err(|error| payload_error(error.to_string()))?;
    rgba_to_png(width, height, rgba.as_raw())
}

#[cfg(target_os = "macos")]
pub(super) fn capture() -> Result<Option<ClipboardImagePayload>, ClipboardError> {
    pasteboard::capture()
}

#[cfg(target_os = "macos")]
pub(super) fn decode_ns_data(
    data: &objc2_foundation::NSData,
) -> Result<ClipboardImagePayload, ClipboardError> {
    use objc2::AnyThread;
    use objc2_app_kit::NSImage;

    let image = NSImage::initWithData(NSImage::alloc(), data)
        .ok_or_else(|| super::payload_error("NSImage rejected clipboard image data"))?;
    normalize_ns_image(&image)
}

#[cfg(target_os = "macos")]
fn normalize_ns_image(
    image: &objc2_app_kit::NSImage,
) -> Result<ClipboardImagePayload, ClipboardError> {
    /* WHY: 元のHEIC等をRustで再decodeせず、AppKitが生成したTIFFだけをPNGへ正規化する。 */
    let tiff = image
        .TIFFRepresentation()
        .ok_or_else(|| super::payload_error("NSImage produced no TIFF representation"))?;
    normalize(tiff.to_vec(), NativeFormat::Tiff)
}

#[cfg(not(target_os = "macos"))]
pub(super) fn capture() -> Result<Option<ClipboardImagePayload>, ClipboardError> {
    Ok(None)
}

#[cfg(all(target_os = "macos", test))]
#[path = "macos.rs"]
mod macos;

#[cfg(target_os = "macos")]
#[path = "native_pasteboard.rs"]
mod pasteboard;
