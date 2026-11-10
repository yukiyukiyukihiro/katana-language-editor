use crate::WorkspaceUnsupportedKind;
use std::path::Path;

pub(super) fn unsupported_kind(path: &Path) -> Option<WorkspaceUnsupportedKind> {
    match super::super::super::admission::unsupported_kind(path) {
        Some(WorkspaceUnsupportedKind::VirtualPath) => Some(WorkspaceUnsupportedKind::VirtualPath),
        Some(
            kind @ (WorkspaceUnsupportedKind::Image | WorkspaceUnsupportedKind::BinaryDocument),
        ) => path.exists().then_some(kind),
        None => None,
    }
}
