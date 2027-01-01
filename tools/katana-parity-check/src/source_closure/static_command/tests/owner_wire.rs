#![cfg(test)]

use super::super::{pins, registration};
use crate::source_closure::{
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    requirement_diagnostic::file_command_route::inventory,
};

#[test]
fn file_save_rejects_foreign_producer_after_successful_inventory_capture() -> Result<(), String> {
    let sdk = SdkSourceRoot::open(fixed_reference_root()?)?;
    let inventory = text(&sdk, pins::INVENTORY)?;
    registration::derive_text(&inventory, |path| text(&sdk, path))?;
    let file = text(&sdk, pins::FILE_COMMANDS)?;
    let changed_inventory = replace_unique(
        &inventory,
        "file_commands::FileCommands::get()",
        "file_commands::ForeignFileCommands::get()",
    )?;
    let changed_file = replace_unique(&file, "impl FileCommands {", "impl ForeignFileCommands {")?;
    assert_foreign_owner_rejected(&sdk, &changed_inventory, &changed_file)
}

fn assert_foreign_owner_rejected(
    sdk: &SdkSourceRoot,
    changed_inventory: &str,
    changed_file: &str,
) -> Result<(), String> {
    let read = |path: &str| foreign_text(sdk, changed_file, path);
    let evidence = inventory::capture(changed_inventory, read)?;
    let file = evidence
        .registrations
        .iter()
        .find(|r| r.path == pins::FILE_COMMANDS)
        .ok_or("file producer missing")?;
    assert_eq!(file.owner, "ForeignFileCommands");
    let error = registration::derive_text(changed_inventory, read)
        .err()
        .ok_or("foreign FileSave producer accepted")?;
    assert!(
        error.contains("fixed inventory producer/order differs at"),
        "{error}"
    );
    assert!(error.contains(pins::FILE_COMMANDS), "{error}");
    Ok(())
}

fn foreign_text(sdk: &SdkSourceRoot, changed_file: &str, path: &str) -> Result<String, String> {
    if path == pins::FILE_COMMANDS {
        Ok(changed_file.to_owned())
    } else {
        text(sdk, path)
    }
}

fn text(sdk: &SdkSourceRoot, path: &str) -> Result<String, String> {
    String::from_utf8(sdk.read(path)?).map_err(|error| error.to_string())
}

fn replace_unique(source: &str, from: &str, to: &str) -> Result<String, String> {
    if source.matches(from).count() != 1 || from == to {
        return Err(format!(
            "owner mutation requires one non-noop target: {from}"
        ));
    }
    let changed = source.replace(from, to);
    assert_ne!(changed, source);
    Ok(changed)
}
