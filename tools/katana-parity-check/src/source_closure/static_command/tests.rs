use std::collections::BTreeSet;

use super::{model::SourceError, pins, registration, selection, source::VerifiedSourceBytes};
use crate::source_closure::{
    fingerprint::sha256_hex,
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    requirement_diagnostic::file_command_route::{save_dispatch, shortcut_arbitration},
};

#[path = "tests/cases.rs"]
mod cases;
#[path = "tests/eligibility.rs"]
mod eligibility;
#[path = "tests/selection_mutations.rs"]
mod selection_mutations;
use cases::{REGISTRATION_MUTATIONS, ROUTE_MUTATIONS, SELECTION_MUTATIONS, change};
use eligibility::check_file_save;
use selection_mutations::{
    assert_context_mutations_rejected, assert_loop_mutation_rejected,
    assert_owner_mutations_rejected, assert_parser_mutation_rejected, selection_inputs,
};
#[path = "tests/owner_wire.rs"]
mod owner_wire;

const INVENTORY_PRODUCER_COUNT: usize = 5;
const INVENTORY_COMMAND_COUNT: usize = 47;
const COMMAND_FIELD_COUNT: usize = 7;

fn fixed() -> Result<VerifiedSourceBytes, String> {
    let sdk = SdkSourceRoot::open(fixed_reference_root()?)?;
    VerifiedSourceBytes::load(|path| sdk.read(path)).map_err(|error| error.to_string())
}

#[test]
fn pinned_raw_blob_rejects_forged_bytes_even_if_their_digest_is_known() -> Result<(), String> {
    let sdk = SdkSourceRoot::open(fixed_reference_root()?)?;
    let changed = VerifiedSourceBytes::load(|path| {
        let mut bytes = sdk.read(path)?;
        if path == pins::FILE_COMMANDS {
            let original = sha256_hex(&bytes);
            bytes.push(b' ');
            let forged_metadata = sha256_hex(&bytes);
            assert_ne!(original, forged_metadata);
        }
        Ok(bytes)
    });
    assert!(
        matches!(changed, Err(SourceError::InvalidSource(reason)) if reason.contains(pins::FILE_COMMANDS))
    );
    Ok(())
}

#[test]
fn ordered_population_keeps_every_command_and_every_field() -> Result<(), String> {
    let bytes = fixed()?;
    let inventory = registration::derive(&bytes)?;
    let all = inventory
        .iter()
        .flat_map(|item| &item.registrations)
        .collect::<Vec<_>>();
    assert_eq!(inventory.len(), 5);
    assert_eq!(all.len(), INVENTORY_COMMAND_COUNT);
    assert_eq!(
        all.iter().map(|row| &row.id).collect::<BTreeSet<_>>().len(),
        INVENTORY_COMMAND_COUNT
    );
    assert!(
        all.iter()
            .enumerate()
            .all(|(i, row)| i == row.inventory_index && row.fields.len() == COMMAND_FIELD_COUNT)
    );
    check_file_save(&bytes, registration::file_commands(&inventory)?)
}

#[test]
fn inventory_ast_refuses_missing_extra_and_reordered_producers() -> Result<(), String> {
    let bytes = fixed()?;
    let inventory = bytes.text(pins::INVENTORY)?;
    let app = "commands.extend(app_commands::AppCommands::get());";
    let file = "commands.extend(file_commands::FileCommands::get());";
    for mutated in [
        change(inventory, app, ""),
        change(inventory, app, &format!("{app}\n{app}")),
        change(
            inventory,
            &format!("{app}\n        {file}"),
            &format!("{file}\n        {app}"),
        ),
    ] {
        assert!(
            registration::derive_text(&mutated, |path| bytes.text(path).map(str::to_owned))
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn inventory_ast_rejects_46_or_48_unique_registrations() -> Result<(), String> {
    let bytes = fixed()?;
    let inventory = bytes.text(pins::INVENTORY)?;
    let app = bytes.text(pins::APP_COMMANDS)?;
    let (_, body) = app.split_once("vec![").ok_or("missing app vector")?;
    let (entry, _) = body.rsplit_once(']').ok_or("unterminated app vector")?;
    let extra = change(entry, "app.settings", "app.extra");
    for replacement in [String::new(), format!("{entry}, {extra}")] {
        let mutated = change(app, entry, &replacement);
        assert!(matches!(registration::derive_text(inventory, |path| {
            if path == pins::APP_COMMANDS { Ok(mutated.clone()) } else { bytes.text(path).map(str::to_owned) }
        }), Err(error) if error.contains("inventory population")));
    }
    Ok(())
}

#[test]
fn save_registration_ast_refuses_foreign_variants_and_wrong_eligibility() -> Result<(), String> {
    let bytes = fixed()?;
    let inventory = bytes.text(pins::INVENTORY)?;
    let file = bytes.text(pins::FILE_COMMANDS)?;
    for &(old, new) in REGISTRATION_MUTATIONS {
        let mutated = change(file, old, new);
        assert!(
            registration::derive_text(inventory, |path| {
                if path == pins::FILE_COMMANDS {
                    Ok(mutated.clone())
                } else {
                    bytes.text(path).map(str::to_owned)
                }
            })
            .is_err()
        );
    }
    Ok(())
}

#[test]
fn selection_ast_refuses_unconditional_winner_and_override_changes() -> Result<(), String> {
    let bytes = fixed()?;
    let context = bytes.text(pins::CONTEXT)?;
    let keys = bytes.text(pins::KEYS)?;
    let shortcuts = bytes.text(pins::SHORTCUTS)?;
    shortcut_arbitration::capture_text(context, keys, shortcuts)?;
    for &(old, new) in SELECTION_MUTATIONS {
        assert!(
            shortcut_arbitration::capture_text(context, keys, &change(shortcuts, old, new))
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn selection_capture_rejects_loop_predicate_parser_and_link_mutations() -> Result<(), String> {
    let bytes = fixed()?;
    selection::derive(&bytes, registration::derive(&bytes)?)?;
    let inventory = registration::derive(&bytes)?;
    let inputs = selection_inputs(&bytes)?;
    assert_loop_mutation_rejected(&bytes, &inputs)?;
    assert_context_mutations_rejected(&bytes, &inputs)?;
    assert_parser_mutation_rejected(&bytes, &inputs)?;
    assert_owner_mutations_rejected(&bytes, &inputs)?;
    assert_eq!(inventory.len(), INVENTORY_PRODUCER_COUNT);
    Ok(())
}

#[test]
fn context_and_os_map_reject_wrong_priority_or_os() -> Result<(), String> {
    let bytes = fixed()?;
    let context = bytes.text(pins::CONTEXT)?;
    let keys = bytes.text(pins::KEYS)?;
    let shortcuts = bytes.text(pins::SHORTCUTS)?;
    let changed_context = change(
        context,
        "if Self::is_recording(ctx)",
        "if Self::is_modal_active(state)",
    );
    assert!(shortcut_arbitration::capture_text(&changed_context, keys, shortcuts).is_err());
    let os = bytes.text(pins::OS_SETTINGS)?;
    selection::os_sites(os)?;
    assert!(selection::os_sites(&change(os, "&self.windows", "&self.linux")).is_err());
    Ok(())
}

#[test]
fn route_ast_refuses_order_changes_and_wrong_dispatch() -> Result<(), String> {
    let bytes = fixed()?;
    let sources = [
        bytes.text(pins::UPDATE)?,
        bytes.text(pins::ACTION)?,
        bytes.text(pins::DISPATCH)?,
        bytes.text(pins::DOCUMENT)?,
    ];
    let [update, action, dispatch, handler] = sources;
    save_dispatch::capture_text(update, action, dispatch, handler)?;
    for &(index, old, new) in ROUTE_MUTATIONS {
        let mut mutated = sources;
        let slot = mutated.get_mut(index).ok_or("invalid test input index")?;
        let replacement = change(slot, old, new);
        *slot = &replacement;
        let [update, action, dispatch, handler] = mutated;
        assert!(save_dispatch::capture_text(update, action, dispatch, handler).is_err());
    }
    Ok(())
}
