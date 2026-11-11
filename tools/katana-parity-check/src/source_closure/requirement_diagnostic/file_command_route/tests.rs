use super::{FILE_COMMANDS, INVENTORY, SHORTCUTS, UPDATE, anchor::verify};
use crate::source_closure::fixed_reference::SdkSourceRoot;

const SOURCE_COUNT: usize = 4;

fn sources() -> Result<[String; SOURCE_COUNT], String> {
    let sdk = SdkSourceRoot::open_default()?;
    [FILE_COMMANDS, INVENTORY, SHORTCUTS, UPDATE]
        .map(|path| String::from_utf8(sdk.read(path)?).map_err(|error| error.to_string()))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| "source count changed".into())
}

#[test]
fn fixed_checkout_connects_file_registration_to_shortcut_dispatch() -> Result<(), String> {
    let [file_commands, inventory, shortcuts, update] = sources()?;
    let anchors = verify(&file_commands, &inventory, &shortcuts, &update)?;
    assert_eq!(anchors.len(), 4);
    assert!(anchors.iter().all(|item| item.start_line > 0));
    Ok(())
}

fn assert_invalid_route(
    file_commands: &str,
    inventory: &str,
    shortcuts: &str,
    update: &str,
) -> Result<(), String> {
    assert!(verify(file_commands, inventory, shortcuts, update).is_err());
    Ok(())
}

#[test]
fn rejects_broken_registration_inventory_and_dispatch_edges() -> Result<(), String> {
    let [file_commands, inventory, shortcuts, update] = sources()?;
    assert_invalid_route(
        &file_commands.replace("file.save", "file.other"),
        &inventory,
        &shortcuts,
        &update,
    )?;
    assert_invalid_route(
        &file_commands,
        &inventory.replace("FileCommands::get", "OtherCommands::get"),
        &shortcuts,
        &update,
    )?;
    assert_invalid_route(
        &file_commands,
        &inventory,
        &shortcuts.replace("cmd.action.clone()", "AppAction::None"),
        &update,
    )?;
    assert_invalid_route(
        &file_commands,
        &inventory,
        &shortcuts,
        &update.replace("self.process_action", "self.ignore_action"),
    )?;
    Ok(())
}
