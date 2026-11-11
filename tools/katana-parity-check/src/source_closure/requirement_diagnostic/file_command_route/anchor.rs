use syn::spanned::Spanned;

use super::{FILE_COMMANDS, INVENTORY, SHORTCUTS, UPDATE};

#[derive(serde::Serialize)]
pub(super) struct Anchor {
    distinction: &'static str,
    path: &'static str,
    pub(super) start_line: usize,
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

pub(super) fn verify(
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
