use super::checkout::read_and_verify;
use crate::source_closure::fingerprint::sha256_hex;

#[path = "file_command_route/anchor.rs"]
mod anchor;
#[path = "file_command_route/command_dispatch.rs"]
pub(in crate::source_closure) mod command_dispatch;
#[path = "file_command_route/dispatch_source.rs"]
mod dispatch_source;
pub(in crate::source_closure) use dispatch_source::{
    COMMAND_SOURCE_SHA256, capture_command_source,
};
#[path = "file_command_route/document_search.rs"]
mod document_search;
#[path = "file_command_route/inventory.rs"]
pub(in crate::source_closure) mod inventory;
#[path = "file_command_route/markdown_authoring.rs"]
mod markdown_authoring;
#[path = "file_command_route/save_dispatch.rs"]
pub(in crate::source_closure) mod save_dispatch;
#[path = "file_command_route/shortcut_arbitration.rs"]
pub(in crate::source_closure) mod shortcut_arbitration;

const FILE_COMMANDS: &str = "crates/katana-ui/src/state/command_inventory/file_commands.rs";
const INVENTORY: &str = "crates/katana-ui/src/state/command_inventory/mod.rs";
const SHORTCUTS: &str = "crates/katana-ui/src/shell_ui/shell_ui_shortcuts.rs";
const UPDATE: &str = "crates/katana-ui/src/shell_ui/shell_ui_update.rs";

mod reference;
pub(in crate::source_closure) use reference::file_command_reference_route;

#[derive(serde::Serialize)]
pub(in crate::source_closure::requirement_diagnostic) struct FileCommandRouteDiagnostic {
    requirement_id: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    sources: Vec<FixedSource>,
    anchors: Vec<anchor::Anchor>,
    command_inventory: inventory::CommandInventoryEvidence,
    command_dispatch: Vec<command_dispatch::CommandDispatch>,
    shortcut_arbitration: shortcut_arbitration::ShortcutArbitration,
    save_dispatch: save_dispatch::SaveDispatch,
    document_search: Vec<shortcut_arbitration::ShortcutRule>,
    markdown_authoring: markdown_authoring::MarkdownAuthoring,
}

#[derive(serde::Serialize)]
struct FixedSource {
    path: &'static str,
    sha256: String,
}

pub(super) fn audit(root: &std::path::Path) -> Result<FileCommandRouteDiagnostic, String> {
    let paths = [FILE_COMMANDS, INVENTORY, SHORTCUTS, UPDATE];
    let bytes = paths
        .iter()
        .map(|path| read_and_verify(root, path))
        .collect::<Result<Vec<_>, _>>()?;
    let texts = source_texts(&bytes)?;
    let [file_commands, inventory, shortcuts, update] = texts.as_slice() else {
        return Err("fixed file-command source inventory changed".into());
    };
    let anchors = anchor::verify(file_commands, inventory, shortcuts, update)?;
    let mut read = |path: &str| shortcut_arbitration::fixed_text(root, path);
    let command_inventory = inventory::capture(inventory, &mut read)?;
    Ok(FileCommandRouteDiagnostic {
        requirement_id: "shortcut.command-inventory-family",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources: fixed_sources(&paths, &bytes),
        anchors,
        command_dispatch: command_dispatch::capture(&command_inventory, &mut read)?,
        markdown_authoring: markdown_authoring::capture(root, &command_inventory)?,
        command_inventory,
        shortcut_arbitration: shortcut_arbitration::capture(root, shortcuts)?,
        save_dispatch: save_dispatch::capture(root, update)?,
        document_search: document_search::capture(root)?,
    })
}

fn fixed_sources(paths: &[&'static str], bytes: &[Vec<u8>]) -> Vec<FixedSource> {
    paths
        .iter()
        .copied()
        .zip(bytes)
        .map(|(path, bytes)| FixedSource {
            path,
            sha256: sha256_hex(bytes),
        })
        .collect()
}

#[cfg(test)]
#[path = "file_command_route/tests.rs"]
mod tests;

fn source_texts(bytes: &[Vec<u8>]) -> Result<Vec<&str>, String> {
    bytes
        .iter()
        .map(|value| std::str::from_utf8(value).map_err(|e| e.to_string()))
        .collect()
}
