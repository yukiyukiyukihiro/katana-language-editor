use syn::spanned::Spanned;

use super::checkout::read_and_verify;
use crate::source_closure::fingerprint::sha256_hex;

#[path = "file_command_route/inventory.rs"]
mod inventory;
#[path = "file_command_route/save_dispatch.rs"]
mod save_dispatch;
#[path = "file_command_route/shortcut_arbitration.rs"]
mod shortcut_arbitration;

const FILE_COMMANDS: &str = "crates/katana-ui/src/state/command_inventory/file_commands.rs";
const INVENTORY: &str = "crates/katana-ui/src/state/command_inventory/mod.rs";
const SHORTCUTS: &str = "crates/katana-ui/src/shell_ui/shell_ui_shortcuts.rs";
const UPDATE: &str = "crates/katana-ui/src/shell_ui/shell_ui_update.rs";

#[derive(serde::Serialize)]
pub(in crate::source_closure::requirement_diagnostic) struct FileCommandRouteDiagnostic {
    requirement_id: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    sources: Vec<FixedSource>,
    anchors: Vec<Anchor>,
    command_inventory: inventory::CommandInventoryEvidence,
    shortcut_arbitration: shortcut_arbitration::ShortcutArbitration,
    save_dispatch: save_dispatch::SaveDispatch,
}

#[derive(serde::Serialize)]
struct FixedSource {
    path: &'static str,
    sha256: String,
}

#[derive(serde::Serialize)]
struct Anchor {
    distinction: &'static str,
    path: &'static str,
    start_line: usize,
    start_column: usize,
    end_line: usize,
    end_column: usize,
}

fn anchor(path: &'static str, distinction: &'static str, span: proc_macro2::Span) -> Anchor {
    let start = span.start();
    let end = span.end();
    Anchor {
        distinction,
        path,
        start_line: start.line,
        start_column: start.column + 1,
        end_line: end.line,
        end_column: end.column + 1,
    }
}

fn contains_tokens(source: &str, expected: &str) -> Result<proc_macro2::Span, String> {
    let file = syn::parse_file(source).map_err(|error| error.to_string())?;
    let expected = expected
        .parse::<proc_macro2::TokenStream>()
        .map_err(|error| error.to_string())?
        .to_string();
    let matches = source_blocks_containing(&file, &expected);
    match matches.as_slice() {
        [span] => Ok(*span),
        _ => Err(format!(
            "expected one source block containing `{expected}`, found {}",
            matches.len()
        )),
    }
}

fn source_blocks_containing(file: &syn::File, expected: &str) -> Vec<proc_macro2::Span> {
    file.items
        .iter()
        .flat_map(|item| match item {
            syn::Item::Impl(item) => item
                .items
                .iter()
                .filter_map(|member| match member {
                    syn::ImplItem::Fn(method) => Some(method.block.span()),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            syn::Item::Fn(function) => vec![function.block.span()],
            _ => Vec::new(),
        })
        .filter(|span| {
            span.source_text()
                .and_then(|text| text.parse::<proc_macro2::TokenStream>().ok())
                .is_some_and(|tokens| tokens.to_string().contains(expected))
        })
        .collect()
}

fn verify(
    file_commands: &str,
    inventory: &str,
    shortcuts: &str,
    update: &str,
) -> Result<Vec<Anchor>, String> {
    let (registrations, inventory_edge) = registration_anchors(file_commands, inventory)?;
    let (resolution, dispatch) = shortcut_dispatch_anchors(shortcuts, update)?;
    Ok(vec![
        anchor(
            FILE_COMMANDS,
            "file_save_registration_witness",
            registrations,
        ),
        anchor(
            INVENTORY,
            "file_commands_added_to_inventory",
            inventory_edge,
        ),
        anchor(
            SHORTCUTS,
            "matched_shortcut_selects_registered_action",
            resolution,
        ),
        anchor(UPDATE, "pending_action_dispatched", dispatch),
    ])
}

fn registration_anchors(
    file_commands: &str,
    inventory: &str,
) -> Result<(proc_macro2::Span, proc_macro2::Span), String> {
    let registrations = contains_tokens(
        file_commands,
        "id: \"file.save\", action: AppAction::SaveDocument",
    )?;
    let inventory_edge = contains_tokens(
        inventory,
        "commands.extend(file_commands::FileCommands::get());",
    )?;
    Ok((registrations, inventory_edge))
}

fn shortcut_dispatch_anchors(
    shortcuts: &str,
    update: &str,
) -> Result<(proc_macro2::Span, proc_macro2::Span), String> {
    let resolution = contains_tokens(shortcuts, "self.pending_action = cmd.action.clone();")?;
    contains_tokens(shortcuts, "let mut commands = CommandInventory::all();")?;
    contains_tokens(
        shortcuts,
        "command_shortcut_consumed(ctx, active_context, raw_shortcut)",
    )?;
    let dispatch = contains_tokens(
        update,
        "let action = self.take_action();
         crate::views::panels::preview::PreviewLogicOps::invalidate_preview_image_cache(ctx, &action,);
         self.process_action(ctx, action);",
    )?;
    contains_tokens(update, "self.handle_shortcuts(ctx);")?;
    Ok((resolution, dispatch))
}

pub(super) fn audit(root: &std::path::Path) -> Result<FileCommandRouteDiagnostic, String> {
    let paths = [FILE_COMMANDS, INVENTORY, SHORTCUTS, UPDATE];
    let bytes = paths
        .iter()
        .map(|path| read_and_verify(root, path))
        .collect::<Result<Vec<_>, _>>()?;
    let texts = bytes
        .iter()
        .map(|value| std::str::from_utf8(value).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let [file_commands, inventory, shortcuts, update] = texts.as_slice() else {
        return Err("fixed file-command source inventory changed".into());
    };
    let anchors = verify(file_commands, inventory, shortcuts, update)?;
    Ok(FileCommandRouteDiagnostic {
        requirement_id: "shortcut.command-inventory-family",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources: fixed_sources(&paths, &bytes),
        anchors,
        command_inventory: inventory::capture(root, inventory)?,
        shortcut_arbitration: shortcut_arbitration::capture(root, shortcuts)?,
        save_dispatch: save_dispatch::capture(root, update)?,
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
