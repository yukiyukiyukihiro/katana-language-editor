#![cfg(test)]

use super::super::super::fixture;
use super::super::{Scenario, TestResult};
use super::{choose, synchronize, verify_receipts, verify_root};
use crate::{WorkspaceBulkClose as Bulk, WorkspaceTabOutcome};

#[test]
fn public_menu_close_all_retains_pinned_record_and_defers_effects() -> TestResult {
    let mut scenario = pinned_scenario()?;
    let (identity, raw_path, pinned) = owner_record(&scenario, 0)?;
    assert!(pinned);
    let before_documents = scenario.owner.borrow().view().documents;
    choose(&mut scenario, "Close All", "a.md")?;
    assert_eq!(scenario.owner.borrow().view().documents, before_documents);
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert_eq!(
        scenario.owner.borrow().pending_tab_bulk_close(),
        Some((Bulk::All, None))
    );

    assert!(scenario.provider.advance_workspace_update()?);
    verify_receipts(&scenario, identity, Some(Bulk::All))?;
    verify_retained_record(&scenario, identity, &raw_path)?;
    verify_history(&scenario)?;
    verify_root(&mut scenario, &["a.md"])
}

#[test]
fn public_menu_close_all_then_restore_latest_history_on_same_root() -> TestResult {
    let mut scenario = pinned_scenario()?;
    let (identity, raw_path, pinned) = owner_record(&scenario, 0)?;
    assert!(pinned);
    choose(&mut scenario, "Close All", "a.md")?;
    assert!(scenario.provider.advance_workspace_update()?);
    verify_receipts(&scenario, identity, Some(Bulk::All))?;
    verify_retained_record(&scenario, identity, &raw_path)?;
    verify_history(&scenario)?;
    verify_root(&mut scenario, &["a.md"])?;

    let before_documents = scenario.owner.borrow().view().documents;
    let before_history = history(&scenario);
    let root_bytes = std::fs::read(&scenario.path)?;
    choose(&mut scenario, "Restore Closed Tab", "a.md")?;
    assert_eq!(scenario.owner.borrow().view().documents, before_documents);
    assert_eq!(history(&scenario), before_history);
    assert_eq!(std::fs::read(&scenario.path)?, root_bytes);
    assert!(scenario.owner.borrow().pending_tab_restore());

    assert!(scenario.provider.advance_workspace_update()?);
    verify_restore_receipt(&scenario)?;
    verify_restored_root(&mut scenario, identity, &raw_path)
}

fn pinned_scenario() -> TestResult<Scenario> {
    Scenario::from_case(fixture::case_with_setup(Some(0), false, |owner| {
        owner.toggle_pin(0)?.binding_epoch?;
        Ok(())
    })?)
}

fn owner_record(
    scenario: &Scenario,
    index: usize,
) -> TestResult<(uuid::Uuid, std::path::PathBuf, bool)> {
    scenario
        .owner
        .borrow()
        .coordinator
        .registry_for_owner()
        .owner_tab_record(index)
        .map(|(identity, path, pinned)| (identity, path.to_owned(), pinned))
        .ok_or_else(|| "pinned root record missing".into())
}

fn verify_retained_record(
    scenario: &Scenario,
    identity: uuid::Uuid,
    raw_path: &std::path::Path,
) -> TestResult {
    let owner = scenario.owner.borrow();
    let registry = owner.coordinator.registry_for_owner();
    assert_eq!(
        registry.owner_tab_record(0),
        Some((identity, raw_path, true))
    );
    assert!(registry.owner_tab_record(1).is_none());
    Ok(())
}

fn verify_history(scenario: &Scenario) -> TestResult {
    assert_eq!(history(scenario), {
        let root = scenario.path.parent().ok_or("fixture root missing")?;
        vec![(root.join("missing.md"), false), (root.join("b.md"), false)]
    });
    Ok(())
}

fn history(scenario: &Scenario) -> Vec<(std::path::PathBuf, bool)> {
    let owner = scenario.owner.borrow();
    owner
        .coordinator
        .registry_for_owner()
        .recently_closed()
        .map(|(path, pinned)| (path.to_owned(), pinned))
        .collect()
}

fn verify_restore_receipt(scenario: &Scenario) -> TestResult {
    let records = scenario.log.drain();
    let [
        WorkspaceTabOutcome::RestoreQueued,
        WorkspaceTabOutcome::Restore(operation),
    ] = records.as_slice()
    else {
        return Err("restore receipt pair missing".into());
    };
    operation.binding_epoch?;
    let report = operation.outcome.as_ref().ok_or("restore omitted report")?;
    let root = scenario.path.parent().ok_or("fixture root missing")?;
    assert_eq!(report.path, root.join("b.md"));
    assert!(
        report
            .final_save
            .as_ref()
            .is_ok_and(|save| !save.has_failed())
    );
    Ok(())
}

fn verify_restored_root(
    scenario: &mut Scenario,
    identity: uuid::Uuid,
    raw_path: &std::path::Path,
) -> TestResult {
    let root = scenario.path.parent().ok_or("fixture root missing")?;
    {
        let owner = scenario.owner.borrow();
        let registry = owner.coordinator.registry_for_owner();
        assert_eq!(
            registry.owner_tab_record(0),
            Some((identity, raw_path, true))
        );
        let (_, restored_path, restored_pinned) = registry
            .owner_tab_record(1)
            .ok_or("restored b.md record missing")?;
        assert_eq!(restored_path, root.join("b.md").as_path());
        assert!(!restored_pinned);
        assert!(registry.owner_tab_record(2).is_none());
        assert_eq!(owner.view().raw_active_index, Some(1));
    }
    assert_eq!(history(scenario), vec![(root.join("missing.md"), false)]);
    let output = synchronize(scenario)?;
    super::accessibility::verify_tab_roles(&output, &["b.md", "a.md"])?;
    assert!(!scenario.provider.advance_workspace_update()?);
    assert!(scenario.log.drain().is_empty());
    Ok(())
}
