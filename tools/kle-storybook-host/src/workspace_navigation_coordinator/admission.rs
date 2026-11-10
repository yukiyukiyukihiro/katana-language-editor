use super::types::WorkspaceUnsupportedKind;
use std::path::Path;

pub(super) fn unsupported_kind(path: &Path) -> Option<WorkspaceUnsupportedKind> {
    if path.to_string_lossy().starts_with("Katana://") {
        return Some(WorkspaceUnsupportedKind::VirtualPath);
    }
    let extension = path.extension()?.to_str()?;
    if image_extension(extension) {
        return Some(WorkspaceUnsupportedKind::Image);
    }
    binary_extension(extension).then_some(WorkspaceUnsupportedKind::BinaryDocument)
}

fn image_extension(extension: &str) -> bool {
    ["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg"]
        .iter()
        .any(|kind| extension.eq_ignore_ascii_case(kind))
}

fn binary_extension(extension: &str) -> bool {
    ["pdf", "docx", "xlsx", "pptx"]
        .iter()
        .any(|kind| extension.eq_ignore_ascii_case(kind))
}
