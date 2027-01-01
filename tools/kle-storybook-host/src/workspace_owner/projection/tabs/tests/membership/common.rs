use super::super::assertions::{assert_rejection, assert_unchanged};
use super::*;
use katana_ui_core::egui::text_command_surface::{TabStripProposalPortError, TabStripTabTarget};
use std::path::PathBuf;

pub(super) fn raw_path(owner: &crate::WorkspaceAppOwner, raw: usize) -> TestResult<PathBuf> {
    owner
        .coordinator
        .registry_for_owner()
        .owner_tab_record(raw)
        .map(|(_, path, _)| path.to_owned())
        .ok_or_else(|| format!("raw tab {raw} missing").into())
}

pub(super) fn raw_target(case: &Case, raw: usize) -> TestResult<TabStripTabTarget> {
    let owner = case.owner.borrow();
    let (identity, path, _) = owner
        .coordinator
        .registry_for_owner()
        .owner_tab_record(raw)
        .ok_or_else(|| format!("raw tab {raw} missing"))?;
    TabCatalog::new(&owner)?
        .tabs
        .into_iter()
        .find(|tab| tab.identity == identity && tab.path == path)
        .map(|tab| tab.target)
        .ok_or_else(|| format!("raw tab {raw} has no catalog occurrence").into())
}

pub(super) fn expect_rejected(
    case: &mut Case,
    nonce: u64,
    operation: TabStripProposalOperation,
    rejection: WorkspaceTabRejection,
) -> TestResult {
    let before = case.snapshot()?;
    assert_eq!(
        case.forward(nonce, operation),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_rejection(case, rejection);
    assert_unchanged(case, &before)
}

pub(super) fn assert_membership_report(case: &Case) -> TestResult {
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::MembershipQueued { group, path },
        WorkspaceTabOutcome::Membership(operation),
    ] = records.as_slice()
    else {
        return Err("typed membership operation report missing".into());
    };
    assert_eq!(group, "g");
    assert_eq!(path, &case.files[2]);
    assert_eq!(operation.binding_epoch, Ok(0));
    let outcome = &operation.outcome;
    assert!(outcome.to_open.is_empty());
    assert!(
        outcome
            .save_before_open
            .as_ref()
            .is_ok_and(|save| !save.has_failed())
    );
    assert!(outcome.first.is_none());
    assert!(outcome.enqueued.is_empty());
    Ok(())
}

pub(super) fn assert_failed_save_report(case: &Case) -> TestResult {
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::MembershipQueued { group, path },
        WorkspaceTabOutcome::Membership(operation),
    ] = records.as_slice()
    else {
        return Err("failed save report missing from membership outcome".into());
    };
    assert_eq!(group, "g");
    assert_eq!(path, &case.files[2]);
    let report = operation
        .outcome
        .save_before_open
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(report.attempts.iter().any(|attempt| {
        attempt.stage == crate::SaveStage::SettingsWrite
            && matches!(&attempt.outcome, crate::SaveOutcome::Failed(_))
    }));
    Ok(())
}
