#![cfg(test)]

use super::super::restore_queue::closed_case;
use super::create_menu::has_button;
use super::{Scenario, TestResult, click, drive, unique_center};
use crate::WorkspaceTabOutcome;
use katana_language_editor::HostProjectionProvider;

fn open_menu(
    scenario: &mut Scenario,
    expected_tab_role: egui::accesskit::Role,
) -> TestResult<egui::FullOutput> {
    let output = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let tab = unique_center(&output, "a.md", expected_tab_role)?;
    click(
        &scenario.context,
        &mut scenario.root,
        tab,
        egui::PointerButton::Secondary,
    )
}

fn queue_restore(scenario: &mut Scenario) -> TestResult {
    let menu = open_menu(scenario, egui::accesskit::Role::Label)?;
    let restore = unique_center(&menu, "Restore Closed Tab", egui::accesskit::Role::Button)
        .map_err(|error| format!("queue phase: {error}; {}", owner_snapshot(scenario)))?;
    click(
        &scenario.context,
        &mut scenario.root,
        restore,
        egui::PointerButton::Primary,
    )?;
    let owner = scenario.owner.borrow();
    assert!(owner.pending_tab_restore());
    assert_eq!(owner.view().documents.len(), 2);
    assert_eq!(
        owner
            .coordinator
            .registry_for_owner()
            .recently_closed()
            .count(),
        1
    );
    Ok(())
}

fn apply_and_synchronize(scenario: &mut Scenario, expected: &std::path::Path) -> TestResult {
    assert!(
        scenario.provider.advance_workspace_update()?,
        "apply phase: no workspace update; {}",
        owner_snapshot(scenario)
    );
    assert_restored_state(scenario, expected);
    let restored = synchronize(scenario)?;
    unique_center(&restored, "b.md", egui::accesskit::Role::Label).map_err(|error| {
        format!(
            "sync phase restored AX tab: {error}; {}",
            owner_snapshot(scenario)
        )
    })?;
    assert!(!scenario.provider.advance_workspace_update()?);
    let menu = open_menu(scenario, egui::accesskit::Role::Button)?;
    assert!(!has_button(&menu, "Restore Closed Tab")?);
    Ok(())
}

fn assert_restored_state(scenario: &Scenario, expected: &std::path::Path) {
    assert!(
        !scenario.owner.borrow().pending_tab_restore(),
        "apply phase: restore remains pending; {}",
        owner_snapshot(scenario)
    );
    assert_eq!(
        scenario.owner.borrow().view().documents.len(),
        3,
        "apply phase document count; {}",
        owner_snapshot(scenario)
    );
    assert!(
        matches!(scenario.log.drain().as_slice(), [WorkspaceTabOutcome::RestoreQueued,
        WorkspaceTabOutcome::Restore(operation)] if operation.outcome.as_ref().is_some_and(|report|
            report.path.as_path() == expected && report.final_save.as_ref().is_ok_and(|save| !save.has_failed())))
    );
}

fn synchronize(scenario: &mut Scenario) -> TestResult<egui::FullOutput> {
    let lease = scenario.provider.synchronize_lease().map_err(|error| {
        format!(
            "sync phase refresh: {error:?}; {}",
            owner_snapshot(scenario)
        )
    })?;
    scenario
        .root
        .synchronize_with_lease(lease)
        .map_err(|error| {
            format!(
                "sync phase root projection: {error}; {}",
                owner_snapshot(scenario)
            )
        })?;
    drive(&scenario.context, &mut scenario.root, Vec::new())
}

fn owner_snapshot(scenario: &Scenario) -> String {
    let owner = scenario.owner.borrow();
    let view = owner.view();
    format!(
        "owner paths={:?}, groups={:?}, active={:?}, raw_active_index={:?}, restore_pending={}",
        view.documents
            .iter()
            .map(|document| &document.path)
            .collect::<Vec<_>>(),
        view.groups,
        view.active,
        view.raw_active_index,
        owner.pending_tab_restore()
    )
}

#[test]
fn public_restore_menu_defers_history_consumption_then_reprojects_restored_tab() -> TestResult {
    let case = closed_case()?;
    let path = case.files[2].clone();
    let bytes = std::fs::read(&path)?;
    let mut scenario = Scenario::from_case(case)?;
    queue_restore(&mut scenario)?;
    assert_eq!(std::fs::read(&path)?, bytes);
    apply_and_synchronize(&mut scenario, &path)?;
    assert_eq!(std::fs::read(&path)?, bytes);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert!(scenario.log.drain().is_empty());
    Ok(())
}
