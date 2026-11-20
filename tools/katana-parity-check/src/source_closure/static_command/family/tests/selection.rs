use super::super::super::{pins, registration, selection};
use super::support::{change, fixed};

#[test]
fn family_selection_keeps_all_47_and_does_not_reuse_save_winner() -> Result<(), String> {
    let bytes = fixed()?;
    let proof = super::super::selection::derive(&bytes, registration::derive(&bytes)?)?;
    assert!(proof.requires_command_eligibility);
    assert_eq!(proof.inventory.len(), 5);
    assert_eq!(
        proof
            .inventory
            .iter()
            .map(|p| p.registrations.len())
            .sum::<usize>(),
        47
    );
    assert_selection_sites(&proof)?;
    let wire = serde_json::to_value(proof).map_err(|error| error.to_string())?;
    assert!(wire.get("winner").is_none());
    assert_eq!(
        wire["binding_policy"],
        "current_os_override_replaces_defaults"
    );
    assert_eq!(
        wire["order_policy"],
        "descending_max_effective_plus_separated_parts_then_inventory_order"
    );
    Ok(())
}

fn assert_selection_sites(proof: &super::super::model::FamilySelection) -> Result<(), String> {
    for name in [
        "selection_loop",
        "context_predicates",
        "shortcut_parsing",
        "os_binding_map",
    ] {
        assert!(
            !proof
                .sites
                .get(name)
                .ok_or("missing selection site")?
                .is_empty()
        );
    }
    Ok(())
}

#[test]
fn common_selection_rejects_override_availability_and_first_match_changes() -> Result<(), String> {
    let bytes = fixed()?;
    let text = bytes.text(pins::SHORTCUTS)?;
    for (old, new) in [
        (
            "if !(cmd.is_available)(&self.state)",
            "if (cmd.is_available)(&self.state)",
        ),
        (
            "self.pending_action = cmd.action.clone();",
            "self.pending_action = AppAction::None;",
        ),
        ("break;", "continue;"),
        (
            "let shortcuts_to_try: Vec<String> = if let Some(custom) = os_bindings.get(cmd.id)",
            "let shortcuts_to_try: Vec<String> = if let Some(custom) = None",
        ),
        (
            "count_mods(b).cmp(&count_mods(a))",
            "count_mods(a).cmp(&count_mods(b))",
        ),
    ] {
        reject(&bytes, &change(text, old, new)?)?;
    }
    Ok(())
}

fn reject(
    bytes: &super::super::super::source::VerifiedSourceBytes,
    shortcuts: &str,
) -> Result<(), String> {
    assert!(
        selection::collect_sites_text(
            bytes.text(pins::CONTEXT)?,
            bytes.text(pins::KEYS)?,
            shortcuts,
            bytes.text(pins::OS_SETTINGS)?,
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn current_os_lookup_change_is_rejected_without_changing_legacy_selector() -> Result<(), String> {
    let bytes = fixed()?;
    let os = bytes.text(pins::OS_SETTINGS)?;
    let changed = change(os, "\"macos\" => &self.macos", "\"macos\" => &self.windows")?;
    assert!(
        selection::collect_sites_text(
            bytes.text(pins::CONTEXT)?,
            bytes.text(pins::KEYS)?,
            bytes.text(pins::SHORTCUTS)?,
            &changed,
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn shared_sites_keep_legacy_save_winner_and_common_serialized_fields() -> Result<(), String> {
    let bytes = fixed()?;
    let old = selection::derive(&bytes, registration::derive(&bytes)?)?;
    let family = super::super::selection::derive(&bytes, registration::derive(&bytes)?)?;
    let old = serde_json::to_value(old).map_err(|error| error.to_string())?;
    let family = serde_json::to_value(family).map_err(|error| error.to_string())?;
    for field in ["inventory", "sites", "binding_policy", "order_policy"] {
        assert_eq!(old[field], family[field], "{field}");
    }
    let conditions = old["winner"]["requires_all"]
        .as_array()
        .ok_or("missing legacy winner")?;
    assert_eq!(conditions.len(), 7);
    assert!(conditions.contains(&serde_json::Value::from("active_document")));
    assert!(family.get("winner").is_none());
    Ok(())
}
