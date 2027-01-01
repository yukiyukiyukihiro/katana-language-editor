use objc2::AnyThread;
use objc2_app_kit::{NSImage, NSPasteboard};
use objc2_foundation::{NSString, ns_string};

use super::{ClipboardImagePayload, NativeFormat, decode_ns_data, normalize, normalize_ns_image};
use crate::ClipboardError;

const NATIVE_TYPE_COUNT: usize = 12;

pub(super) fn capture() -> Result<Option<ClipboardImagePayload>, ClipboardError> {
    objc2::rc::autoreleasepool(|_| capture_pasteboard(&NSPasteboard::generalPasteboard()))
}

fn capture_pasteboard(
    pasteboard: &NSPasteboard,
) -> Result<Option<ClipboardImagePayload>, ClipboardError> {
    if let Some(payload) = direct_png(pasteboard)? {
        return Ok(Some(payload));
    }
    let mut errors = Vec::new();
    if let Some(payload) = native_candidates(pasteboard, &mut errors) {
        return Ok(Some(payload));
    }
    if let Some(payload) = collect_candidate(pasteboard_image(pasteboard), &mut errors) {
        return Ok(Some(payload));
    }
    if let Some(payload) = raw_fallback(pasteboard, &mut errors) {
        return Ok(Some(payload));
    }
    if errors.is_empty() {
        Ok(None)
    } else {
        Err(super::super::payload_error(errors.join("; ")))
    }
}

fn direct_png(pasteboard: &NSPasteboard) -> Result<Option<ClipboardImagePayload>, ClipboardError> {
    match pasteboard.dataForType(ns_string!("public.png")) {
        Some(data) if !data.is_empty() => normalize(data.to_vec(), NativeFormat::Png).map(Some),
        _ => Ok(None),
    }
}

fn native_types() -> [&'static NSString; NATIVE_TYPE_COUNT] {
    /* WHY: 先頭二項は固定参照のNSPasteboardTypePNG/TIFFの文字列値で、重複も順序も維持する。 */
    [
        ns_string!("public.png"),
        ns_string!("public.tiff"),
        ns_string!("public.png"),
        ns_string!("public.jpeg"),
        ns_string!("public.tiff"),
        ns_string!("public.heic"),
        ns_string!("public.heif"),
        ns_string!("com.compuserve.gif"),
        ns_string!("org.webmproject.webp"),
        ns_string!("Apple PNG pasteboard type"),
        ns_string!("Apple TIFF pasteboard type"),
        ns_string!("NeXT TIFF v4.0 pasteboard type"),
    ]
}

fn native_candidates(
    pasteboard: &NSPasteboard,
    errors: &mut Vec<String>,
) -> Option<ClipboardImagePayload> {
    for data_type in native_types() {
        let Some(data) = pasteboard.dataForType(data_type) else {
            continue;
        };
        if data.is_empty() {
            continue;
        }
        match decode_ns_data(&data) {
            Ok(payload) => return Some(payload),
            Err(error) => errors.push(format!("{data_type}: {error}")),
        }
    }
    None
}

fn pasteboard_image(
    pasteboard: &NSPasteboard,
) -> Result<Option<ClipboardImagePayload>, ClipboardError> {
    NSImage::initWithPasteboard(NSImage::alloc(), pasteboard)
        .map(|image| normalize_ns_image(&image))
        .transpose()
}

fn raw_fallback(
    pasteboard: &NSPasteboard,
    errors: &mut Vec<String>,
) -> Option<ClipboardImagePayload> {
    let formats = [
        (ns_string!("public.png"), NativeFormat::Png),
        (ns_string!("public.jpeg"), NativeFormat::Jpeg),
        (ns_string!("public.tiff"), NativeFormat::Tiff),
    ];
    for (data_type, format) in formats {
        if let Some(data) = pasteboard.dataForType(data_type) {
            let candidate = normalize(data.to_vec(), format).map(Some);
            if let Some(payload) = collect_candidate(candidate, errors) {
                return Some(payload);
            }
        }
    }
    None
}

fn collect_candidate(
    candidate: Result<Option<ClipboardImagePayload>, ClipboardError>,
    errors: &mut Vec<String>,
) -> Option<ClipboardImagePayload> {
    match candidate {
        Ok(payload) => payload,
        Err(error) => {
            errors.push(error.to_string());
            None
        }
    }
}
