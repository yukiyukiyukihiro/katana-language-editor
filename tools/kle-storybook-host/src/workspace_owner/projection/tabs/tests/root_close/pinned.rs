#![cfg(test)]

use super::super::super::fixture;
use super::super::{Scenario, TestResult};
use super::{choose, verify_receipts, verify_root};
use crate::WorkspaceBulkClose as Bulk;

#[test]
fn public_menu_close_all_retains_pinned_record_and_defers_effects() -> TestResult {
    let case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.toggle_pin(0)?.binding_epoch?;
        Ok(())
    })?;
    let mut scenario = Scenario::from_case(case)?;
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
    let owner = scenario.owner.borrow();
    let root = scenario.path.parent().ok_or("fixture root missing")?;
    let history = owner
        .coordinator
        .registry_for_owner()
        .recently_closed()
        .map(|(path, pinned)| (path.to_owned(), pinned))
        .collect::<Vec<_>>();
    assert_eq!(
        history,
        vec![(root.join("missing.md"), false), (root.join("b.md"), false)]
    );
    Ok(())
}
