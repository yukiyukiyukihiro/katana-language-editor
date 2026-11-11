use super::{CommandDispatch, PRIMARY, SECONDARY, STAGES, capture, route, stage};
use crate::source_closure::{
    fixed_reference::fixed_reference_root,
    requirement_diagnostic::file_command_route::{
        INVENTORY, inventory, shortcut_arbitration::fixed_text,
    },
};

#[test]
fn binds_each_registered_command_to_its_dispatch_arm() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let inventory =
        inventory::capture(&fixed_text(root, INVENTORY)?, |path| fixed_text(root, path))?;
    let routes = capture(&inventory, |path| fixed_text(root, path))?;
    assert_eq!(routes.len(), 47);
    for (id, variant, method, steps) in [
        (
            "view.search_modal",
            "ToggleSearchModal",
            "show_search_modal",
            1,
        ),
        (
            "view.doc_search",
            "ToggleDocSearch",
            "DocSearchQueryChanged",
            2,
        ),
        (
            "help.check_updates",
            "CheckForUpdates",
            "start_update_check",
            3,
        ),
    ] {
        assert_route(&routes, id, variant, method, steps)?;
    }
    Ok(())
}

fn assert_route(
    routes: &[CommandDispatch],
    id: &str,
    variant: &str,
    method: &str,
    steps: usize,
) -> Result<(), String> {
    let route = routes
        .iter()
        .find(|route| route.command_id == id)
        .ok_or(id)?;
    assert_eq!(route.action_variant, variant);
    assert_eq!(route.steps.len(), steps);
    let (terminal, forwarded) = route.steps.split_last().ok_or("missing terminal arm")?;
    assert!(!terminal.forwarded && terminal.arm.raw.contains(method));
    assert!(forwarded.iter().all(|step| step.forwarded));
    Ok(())
}

#[test]
fn rejects_changed_dispatch_fallback_guards_and_missing_routes() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let [primary_spec, secondary_spec, ..] = &STAGES;
    let primary = fixed_text(root, PRIMARY)?;
    let secondary = fixed_text(root, SECONDARY)?;
    let wrong_fallback =
        primary.replace("self.dispatch_secondary(ctx, other)", "self.ignore(other)");
    let guarded = secondary.replace(
        "AppAction::ToggleDocSearch =>",
        "AppAction::ToggleDocSearch if false =>",
    );
    let shadowed = primary.replace(
        "AppAction::SaveDocument =>",
        "_ => (), AppAction::SaveDocument =>",
    );
    assert_ne!(wrong_fallback, primary);
    assert_ne!(guarded, secondary);
    assert_ne!(shadowed, primary);
    assert!(stage(primary_spec, &wrong_fallback).is_err());
    assert!(stage(primary_spec, &shadowed).is_err());
    assert!(stage(secondary_spec, &guarded).is_err());
    let stages = [
        stage(primary_spec, &primary)?,
        stage(secondary_spec, &secondary)?,
    ];
    assert!(route(&stages, "test", "AppAction::Missing").is_err());
    Ok(())
}
