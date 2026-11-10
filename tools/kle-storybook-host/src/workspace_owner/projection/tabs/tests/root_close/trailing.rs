#![cfg(test)]

use super::super::super::fixture;
use super::super::{Scenario, TestResult, click, drive, unique_center};
use super::{record_identity, verify_receipts, verify_root};
use crate::WorkspaceBulkClose as Bulk;

#[test]
fn public_trailing_close_defers_the_single_tab_effect_and_updates_the_same_root() -> TestResult {
    let case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.close_documents_bulk(Bulk::Others(0))?.binding_epoch?;
        Ok(())
    })?;
    let mut scenario = Scenario::from_case(case)?;
    let identity = record_identity(&scenario, None)?;
    let before = scenario.owner.borrow().view().documents;
    let initial = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    let trailing = unique_center(&initial, "Close", egui::accesskit::Role::Button)?;
    click(
        &scenario.context,
        &mut scenario.root,
        trailing,
        egui::PointerButton::Primary,
    )?;
    assert_eq!(scenario.owner.borrow().view().documents, before);
    assert_eq!(
        scenario.owner.borrow().pending_tab_close_identity(),
        Some(identity)
    );
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert!(scenario.provider.advance_workspace_update()?);
    verify_receipts(&scenario, identity, None)?;
    verify_root(&mut scenario, &[])
}
