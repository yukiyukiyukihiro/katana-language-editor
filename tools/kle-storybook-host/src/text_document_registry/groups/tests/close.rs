#[path = "close/boundaries.rs"]
mod boundaries;
#[path = "close/disk.rs"]
mod disk;
#[path = "close/identity.rs"]
mod identity;
#[path = "close/masks.rs"]
mod masks;
#[path = "close/matrix.rs"]
mod matrix;
#[path = "close/queue.rs"]
mod queue;
#[path = "close/restore.rs"]
mod restore;
#[path = "close/state.rs"]
mod state;

use crate::TextTabGroup;
use crate::text_document_registry::tests::{TestResult, TextDocumentRegistry, write};
use std::path::Path;

pub(super) fn open_four(
    root: &Path,
) -> TestResult<(TextDocumentRegistry, Vec<std::path::PathBuf>)> {
    let paths = ["a", "b", "c", "d"]
        .into_iter()
        .map(|name| write(root, name, name.as_bytes()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut registry = TextDocumentRegistry::new();
    for path in &paths {
        registry.activate_text(path, false)?;
    }
    Ok((registry, paths))
}

pub(super) fn group_from_paths(id: &str, paths: &[std::path::PathBuf]) -> TextTabGroup {
    let members = paths
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    TextTabGroup {
        id: id.to_owned(),
        name: id.to_owned(),
        color_hex: "#000".to_owned(),
        collapsed: false,
        members,
    }
}
