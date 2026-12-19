#![cfg(test)]

use super::create_menu::close_scope::menu_button_center_with_anchor_role;
use super::{Scenario, TestResult, click, drive, unique_center};
use crate::{WorkspaceBulkClose as Bulk, WorkspaceTabOutcome};
use katana_language_editor::HostProjectionProvider;

#[path = "root_close/accessibility.rs"]
mod accessibility;
#[path = "root_close/pinned.rs"]
mod pinned;
#[path = "root_close/reselect.rs"]
mod reselect;
#[path = "root_close/trailing.rs"]
mod trailing;

#[test]
fn public_menu_close_scopes_wait_for_advance_then_update_the_same_root() -> TestResult {
    for (label, bulk, remaining) in [
        ("Close", None, vec!["missing.md", "b.md"]),
        ("Close Others", Some(Bulk::Others(0)), vec!["a.md"]),
        ("Close All", Some(Bulk::All), vec![]),
        ("Close Tabs to Right", Some(Bulk::Right(0)), vec!["a.md"]),
        ("Close Tabs to Left", Some(Bulk::Left(2)), vec!["b.md"]),
    ] {
        let mut scenario = Scenario::new()?;
        let identity = record_identity(&scenario, bulk)?;
        let before = scenario.owner.borrow().view().documents;
        choose(&mut scenario, label, tab_label(bulk))?;
        assert_eq!(scenario.owner.borrow().view().documents, before);
        assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
        assert!(scenario.provider.advance_workspace_update()?);
        verify_receipts(&scenario, identity, bulk)?;
        verify_root(&mut scenario, &remaining)?;
    }
    Ok(())
}

fn tab_label(bulk: Option<Bulk>) -> &'static str {
    if matches!(bulk, Some(Bulk::Left(_))) {
        "b.md"
    } else {
        "a.md"
    }
}

fn record_identity(scenario: &Scenario, bulk: Option<Bulk>) -> TestResult<uuid::Uuid> {
    let index = if matches!(bulk, Some(Bulk::Left(_))) {
        2
    } else {
        0
    };
    scenario
        .owner
        .borrow()
        .coordinator
        .registry_for_owner()
        .owner_tab_record(index)
        .map(|(identity, _, _)| identity)
        .ok_or_else(|| "root tab record missing".into())
}

fn choose(scenario: &mut Scenario, label: &str, tab_label: &str) -> TestResult {
    let anchor_role = if tab_label == "a.md" {
        egui::accesskit::Role::Label
    } else {
        egui::accesskit::Role::Button
    };
    let initial = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let tab = unique_center(&initial, tab_label, anchor_role)?;
    let menu = click(
        &scenario.context,
        &mut scenario.root,
        tab,
        egui::PointerButton::Secondary,
    )?;
    let point = menu_button_center_with_anchor_role(&menu, label, tab_label, anchor_role)?;
    click(
        &scenario.context,
        &mut scenario.root,
        point,
        egui::PointerButton::Primary,
    )?;
    Ok(())
}

fn verify_receipts(scenario: &Scenario, identity: uuid::Uuid, bulk: Option<Bulk>) -> TestResult {
    let records = scenario.log.drain();
    let [queued, WorkspaceTabOutcome::Close(operation)] = records.as_slice() else {
        return Err("queued and applied close pair missing".into());
    };
    verify_scope(scenario, identity, queued, &operation.outcome, bulk);
    operation.binding_epoch?;
    let save = operation
        .outcome
        .persistence
        .as_ref()
        .ok_or("close save missing")?
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(!save.has_failed());
    Ok(())
}

fn verify_scope(
    scenario: &Scenario,
    identity: uuid::Uuid,
    queued: &WorkspaceTabOutcome,
    report: &crate::WorkspaceCloseReport,
    bulk: Option<Bulk>,
) {
    match bulk {
        Some(scope) => {
            assert!(
                matches!(queued, WorkspaceTabOutcome::BulkCloseQueued(actual) if *actual == scope)
            );
            assert_eq!(report.outcome, crate::WorkspaceCloseOutcome::BulkProcessed);
        }
        None => {
            assert!(
                matches!(queued, WorkspaceTabOutcome::CloseQueued(record) if *record == identity)
            );
            assert!(matches!(&report.outcome,
                crate::WorkspaceCloseOutcome::Closed { path: Some(path) } if path == &scenario.path));
        }
    }
}

fn verify_root(scenario: &mut Scenario, names: &[&str]) -> TestResult {
    verify_paths(scenario, names)?;
    let expected_active_index = (!names.is_empty()).then_some(0);
    assert_eq!(
        scenario.owner.borrow().view().raw_active_index,
        expected_active_index,
        "owner raw active index"
    );
    let output = synchronize(scenario)?;
    accessibility::verify_tab_roles(&output, names)?;
    assert!(!scenario.provider.advance_workspace_update()?);
    assert!(scenario.log.drain().is_empty());
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}

fn verify_paths(scenario: &Scenario, names: &[&str]) -> TestResult {
    let parent = scenario.path.parent().ok_or("fixture parent missing")?;
    let paths = names
        .iter()
        .map(|name| parent.join(name))
        .collect::<Vec<_>>();
    assert_eq!(
        scenario
            .owner
            .borrow()
            .view()
            .documents
            .iter()
            .map(|doc| doc.path.clone())
            .collect::<Vec<_>>(),
        paths
    );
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
