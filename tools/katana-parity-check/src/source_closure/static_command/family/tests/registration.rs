use super::super::super::{pins, registration};
use super::super::{
    registration::source_slice,
    specs::{COMMAND_COUNT, FIELD_COUNT, SPECIFICATIONS},
};
use super::support::{change, collect, fixed, replace_site};

#[test]
fn all_six_registrations_preserve_seven_fields_order_and_empty_shortcut() -> Result<(), String> {
    let bytes = fixed()?;
    let inventory = registration::derive(&bytes)?;
    let file = registration::file_commands(&inventory)?;
    let text = bytes.text(pins::FILE_COMMANDS)?;
    assert_eq!(file.len(), COMMAND_COUNT);
    let commands = collect(&bytes, text)?;
    for (index, (entry, spec)) in file.iter().zip(SPECIFICATIONS).enumerate() {
        assert_eq!(entry.id, spec.id);
        assert_eq!(entry.fields.len(), FIELD_COUNT);
        assert_eq!(entry.producer_index, index);
        assert_eq!(entry.inventory_index, index + 1);
    }
    assert_eq!(commands.len(), COMMAND_COUNT);
    assert_eq!(
        inventory
            .iter()
            .map(|p| p.registrations.len())
            .sum::<usize>(),
        47
    );
    Ok(())
}

#[test]
fn each_of_42_field_mutations_is_rejected_at_ast_layer_not_pin_layer() -> Result<(), String> {
    let bytes = fixed()?;
    let inventory = registration::derive(&bytes)?;
    let text = bytes.text(pins::FILE_COMMANDS)?;
    let mut checked = 0;
    for entry in registration::file_commands(&inventory)? {
        for field in entry.fields.values() {
            let mutated = replace_site(text, field, "unknown()")?;
            assert_ne!(mutated, text);
            assert!(collect(&bytes, &mutated).is_err());
            checked += 1;
        }
    }
    assert_eq!(checked, COMMAND_COUNT * FIELD_COUNT);
    Ok(())
}

#[test]
fn each_missing_duplicate_or_foreign_registration_is_rejected() -> Result<(), String> {
    let bytes = fixed()?;
    let inventory = registration::derive(&bytes)?;
    let text = bytes.text(pins::FILE_COMMANDS)?;
    for entry in registration::file_commands(&inventory)? {
        let raw = source_slice(text, &entry.construction_item)?;
        let missing = change(text, &format!("{raw},"), "")?;
        let duplicate = replace_site(text, &entry.construction_item, &format!("{raw}, {raw}"))?;
        let id = entry.fields.get("id").ok_or("missing ID field")?;
        let foreign = replace_site(text, id, "\"foreign.command\"")?;
        for mutated in [missing, duplicate, foreign] {
            assert!(collect(&bytes, &mutated).is_err());
        }
    }
    Ok(())
}

#[test]
fn adjacent_command_swaps_preserve_count_but_are_rejected() -> Result<(), String> {
    let bytes = fixed()?;
    let inventory = registration::derive(&bytes)?;
    let text = bytes.text(pins::FILE_COMMANDS)?;
    for pair in registration::file_commands(&inventory)?.windows(2) {
        let [left, right] = pair else {
            return Err("invalid neighbor pair".into());
        };
        let a = &left.construction_item;
        let b = &right.construction_item;
        let middle = text
            .get(a.bytes.end..b.bytes.start)
            .ok_or("bad separator")?;
        let replacement = format!(
            "{}{middle}{}",
            source_slice(text, b)?,
            source_slice(text, a)?
        );
        let mut mutated = text.to_owned();
        mutated.replace_range(a.bytes.start..b.bytes.end, &replacement);
        assert_ne!(mutated, text);
        assert!(collect(&bytes, &mutated).is_err());
    }
    Ok(())
}

#[test]
fn foreign_owner_shadow_conditional_or_extra_impl_shapes_are_rejected() -> Result<(), String> {
    let bytes = fixed()?;
    let text = bytes.text(pins::FILE_COMMANDS)?;
    for (old, new) in [
        (
            "use crate::app_state::AppAction;",
            "use foreign::AppAction;",
        ),
        ("pub struct FileCommands;", "pub struct ForeignCommands;"),
        ("impl FileCommands {", "#[cfg(any())] impl FileCommands {"),
        (
            "impl FileCommands {",
            "mod AppAction {} impl FileCommands {",
        ),
        ("pub fn get()", "pub const fn get()"),
        ("impl FileCommands {", "impl FileCommands { fn foreign() {}"),
    ] {
        assert!(collect(&bytes, &change(text, old, new)?).is_err());
    }
    Ok(())
}

#[test]
fn missing_duplicate_and_unknown_fields_are_rejected_for_each_command() -> Result<(), String> {
    let bytes = fixed()?;
    let inventory = registration::derive(&bytes)?;
    let text = bytes.text(pins::FILE_COMMANDS)?;
    for entry in registration::file_commands(&inventory)? {
        let raw = source_slice(text, &entry.construction_item)?;
        for replacement in [
            "",
            "group: CommandGroup::File, group: CommandGroup::File,",
            "group: CommandGroup::File, foreign_field: true,",
        ] {
            let changed = change(raw, "group: CommandGroup::File,", replacement)?;
            let file = replace_site(text, &entry.construction_item, &changed)?;
            assert!(collect(&bytes, &file).is_err());
        }
    }
    Ok(())
}

#[test]
fn original_47_command_diagnostic_wire_aggregate_pin_remains_unchanged() -> Result<(), String> {
    use crate::source_closure::{
        fingerprint::sha256_hex,
        requirement_diagnostic::file_command_route::{
            COMMAND_SOURCE_SHA256, capture_command_source,
        },
    };
    let bytes = fixed()?;
    let owned = pins::FILES
        .iter()
        .map(|(path, _)| {
            let text = bytes.text(path)?;
            Ok((*path, sha256_hex(text.as_bytes()), text))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let sources = owned
        .iter()
        .map(|(path, sha, text)| (*path, sha.as_str(), *text))
        .collect::<Vec<_>>();
    assert_eq!(
        capture_command_source(&sources, true)?.as_deref(),
        Some(COMMAND_SOURCE_SHA256)
    );
    Ok(())
}
