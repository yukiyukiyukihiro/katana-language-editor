use super::{capture, read_and_verify};
use crate::source_closure::fixed_reference::fixed_reference_root;

#[test]
fn records_all_fixed_command_registrations_and_callback_bytes() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let bytes = read_and_verify(root, super::super::INVENTORY)?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    let inventory = capture(root, text)?;
    let commands: Vec<_> = inventory
        .registrations
        .iter()
        .flat_map(|source| &source.commands)
        .collect();
    assert_eq!(commands.len(), 47);
    let save = commands
        .into_iter()
        .find(|command| command.id == "file.save")
        .ok_or("file.save missing")?;
    assert_eq!(save.fields["action"].raw, "AppAction::SaveDocument");
    assert_eq!(save.fields["default_shortcuts"].raw, r#"&["primary+S"]"#);
    assert!(
        save.fields["is_available"]
            .raw
            .contains("active_doc_idx.is_some()")
    );
    assert!(
        save.fields["label"]
            .raw
            .contains("I18nOps::get().menu.save")
    );
    Ok(())
}

#[test]
fn rejects_additional_inventory_mutation_instead_of_omitting_it() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let bytes = read_and_verify(root, super::super::INVENTORY)?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    let changed = text.replace(
        "commands.extend(app_commands::AppCommands::get());",
        "commands.push(extra); commands.extend(app_commands::AppCommands::get());",
    );
    assert_ne!(text, changed);
    assert!(capture(root, &changed).is_err());
    Ok(())
}
