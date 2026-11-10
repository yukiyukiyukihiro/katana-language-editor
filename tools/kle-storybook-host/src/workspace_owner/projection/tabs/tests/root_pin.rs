#![cfg(test)]

use super::{Scenario, TestResult, click, drive, unique_center};
use crate::WorkspaceTabOutcome;
use katana_language_editor::HostProjectionProvider;

fn choose_pin_menu(scenario: &mut Scenario) -> TestResult {
    let output = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let tab = unique_center(&output, "a.md", egui::accesskit::Role::Label)?;
    let menu = click(
        &scenario.context,
        &mut scenario.root,
        tab,
        egui::PointerButton::Secondary,
    )?;
    let pin = unique_center(&menu, "Pin", egui::accesskit::Role::Button)?;
    click(
        &scenario.context,
        &mut scenario.root,
        pin,
        egui::PointerButton::Primary,
    )?;
    Ok(())
}

fn synchronize(scenario: &mut Scenario) -> TestResult<egui::FullOutput> {
    let lease = scenario
        .provider
        .synchronize_lease()
        .map_err(|error| format!("refresh: {error:?}"))?;
    scenario
        .root
        .synchronize_with_lease(lease)
        .map_err(|error| error.to_string())?;
    drive(&scenario.context, &mut scenario.root, Vec::new())
}

fn apply_pin(scenario: &mut Scenario, value: bool) -> TestResult {
    assert_eq!(scenario.owner.borrow().pending_tab_pin(), Some(0));
    assert_eq!(scenario.owner.borrow().view().documents[0].pinned, !value);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert!(scenario.provider.advance_workspace_update()?);
    assert_eq!(
        scenario.owner.borrow().view().documents[0].path,
        scenario.path
    );
    assert_eq!(scenario.owner.borrow().view().documents[0].pinned, value);
    assert!(matches!(scenario.log.drain().as_slice(), [
        WorkspaceTabOutcome::PinQueued(0), WorkspaceTabOutcome::Pin(operation)
    ] if operation.outcome.pinned == Some(value) && operation.outcome.persistence.as_ref().is_ok_and(|save| !save.has_failed())));
    assert!(!scenario.provider.advance_workspace_update()?);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}

#[test]
fn public_menu_pin_and_trailing_unpin_defer_each_effect_until_advance() -> TestResult {
    let mut scenario = Scenario::new()?;
    choose_pin_menu(&mut scenario)?;
    apply_pin(&mut scenario, true)?;
    let pinned = synchronize(&mut scenario)?;
    let unpin = unique_center(&pinned, "Unpin", egui::accesskit::Role::Button)?;
    click(
        &scenario.context,
        &mut scenario.root,
        unpin,
        egui::PointerButton::Primary,
    )?;
    apply_pin(&mut scenario, false)?;
    synchronize(&mut scenario)?;
    assert!(scenario.log.drain().is_empty());
    Ok(())
}
