use super::{
    ast::{checked_tokens, site},
    model::{InventoryProducer, OrderedRegistration},
    pins,
    source::VerifiedSourceBytes,
};
use crate::source_closure::requirement_diagnostic::file_command_route::inventory::{
    self, Command, Registration,
};

pub(super) const SAVE_ID: &str = "file.save";
const FILE_COMMAND_COUNT: usize = 47;
const PRODUCERS: [(&str, &str, usize); 5] = [
    (pins::APP_COMMANDS, "AppCommands::get", 1),
    (pins::FILE_COMMANDS, "FileCommands::get", 6),
    (pins::VIEW_COMMANDS, "ViewCommands::get", 16),
    (pins::HELP_COMMANDS, "HelpCommands::get", 8),
    (pins::EDIT_COMMANDS, "EditCommands::get", 16),
];
pub(super) const FILE_IDS: [&str; 6] = [
    "file.open_workspace",
    "file.open_file_current_workspace",
    "file.close_workspace",
    SAVE_ID,
    "file.close_document",
    "file.restore_closed",
];

pub(super) fn derive(bytes: &VerifiedSourceBytes) -> Result<Vec<InventoryProducer>, String> {
    derive_text(bytes.text(pins::INVENTORY)?, |path| {
        bytes.text(path).map(str::to_owned)
    })
}

pub(super) fn derive_text(
    inventory: &str,
    mut read: impl FnMut(&str) -> Result<String, String>,
) -> Result<Vec<InventoryProducer>, String> {
    let evidence = inventory::capture(inventory, &mut read)?;
    let mut offset = 0;
    let mut producers = Vec::new();
    for (actual, (path, owner, count)) in evidence.registrations.iter().zip(PRODUCERS) {
        if actual.path != path
            || format!("{}::get", actual.owner) != owner
            || actual.commands.len() != count
        {
            return Err(format!("fixed inventory producer/order differs at {path}"));
        }
        producers.push(producer(inventory, &read(path)?, owner, offset, actual)?);
        offset += count;
    }
    if producers.len() != PRODUCERS.len() || offset != FILE_COMMAND_COUNT {
        return Err("fixed ordered inventory is not 5 producers / 47 commands".into());
    }
    Ok(producers)
}

fn producer(
    inventory: &str,
    text: &str,
    owner: &'static str,
    offset: usize,
    actual: &Registration,
) -> Result<InventoryProducer, String> {
    if actual.path == pins::FILE_COMMANDS {
        verify_file_commands(&actual.commands)?;
    }
    let registrations = actual
        .commands
        .iter()
        .enumerate()
        .map(|(index, command)| registration(text, &actual.path, owner, index, offset, command))
        .collect::<Result<Vec<_>, _>>()?;
    let extension = site(
        pins::INVENTORY,
        inventory,
        "CommandInventory::all",
        "extension_call",
        &actual.inventory_extension,
    )?;
    Ok(InventoryProducer {
        extension,
        registrations,
    })
}

fn registration(
    text: &str,
    path: &str,
    owner: &'static str,
    index: usize,
    offset: usize,
    command: &Command,
) -> Result<OrderedRegistration, String> {
    let construction_item = site(path, text, owner, "command_inventory_item", &command.source)?;
    let fields = command
        .fields
        .iter()
        .map(|(name, evidence)| {
            Ok((
                name.clone(),
                site(path, text, owner, "field_expression", evidence)?,
            ))
        })
        .collect::<Result<_, String>>()?;
    Ok(OrderedRegistration {
        id: command.id.clone(),
        producer_index: index,
        inventory_index: offset + index,
        construction_item,
        fields,
    })
}

fn verify_file_commands(commands: &[Command]) -> Result<(), String> {
    let ids = commands.iter().map(|cmd| cmd.id.as_str());
    if !ids.eq(FILE_IDS) {
        return Err("fixed FileCommands registration IDs/order differs".into());
    }
    let save = commands
        .iter()
        .find(|cmd| cmd.id == SAVE_ID)
        .ok_or("missing file.save")?;
    verify_save_fields(save)
}

fn verify_save_fields(save: &Command) -> Result<(), String> {
    for (field, expected) in [
        ("action", "AppAction::SaveDocument"),
        ("group", "CommandGroup::File"),
        ("context", "ShortcutContext::Global"),
        ("label", "|| I18nOps::get().menu.save.clone()"),
        (
            "is_available",
            "|state| state.document.active_doc_idx.is_some()",
        ),
        ("default_shortcuts", "&[\"primary+S\"]"),
    ] {
        let actual = save
            .fields
            .get(field)
            .ok_or_else(|| format!("missing save field {field}"))?;
        checked_tokens(&actual.raw, expected, field)?;
    }
    Ok(())
}

pub(super) fn file_commands(
    inventory: &[InventoryProducer],
) -> Result<&[OrderedRegistration], String> {
    let producer = inventory
        .iter()
        .find(|producer| {
            producer
                .registrations
                .first()
                .is_some_and(|entry| entry.construction_item.path == pins::FILE_COMMANDS)
        })
        .ok_or("missing FileCommands producer")?;
    Ok(&producer.registrations)
}
