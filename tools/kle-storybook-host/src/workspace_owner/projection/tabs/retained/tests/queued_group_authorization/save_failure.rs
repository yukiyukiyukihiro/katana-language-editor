use super::support::{Case, TestResult};
use crate::{SaveFailure, SaveOutcome, SaveStage, WorkspaceSaveReport};

#[test]
fn failed_save_is_reported_and_next_rename_is_accepted() -> TestResult {
    let mut case = Case::new()?;
    let blocker = case.directory.path().join("settings-blocker");
    std::fs::create_dir(&blocker)?;
    case.owner.borrow_mut().context.store =
        crate::AppGroupStore::new(blocker, case.directory.path().join("global.json"));
    let first = rename_and_apply(&mut case, 1, "First")?;
    assert!(first.has_failed());
    assert!(
        first
            .attempts
            .iter()
            .any(|attempt| attempt.stage == SaveStage::SettingsWrite
                && matches!(attempt.outcome, SaveOutcome::Failed(SaveFailure::Io { .. })))
    );
    assert_eq!(case.owner.borrow().view().groups.groups()[0].name, "First");
    assert!(rename_and_apply(&mut case, 2, "Second")?.has_failed());
    assert_eq!(case.owner.borrow().view().groups.groups()[0].name, "Second");
    Ok(())
}

fn rename_and_apply(case: &mut Case, nonce: u64, name: &str) -> TestResult<WorkspaceSaveReport> {
    let proposal = case.rename(name);
    case.forward(nonce, proposal)
        .map_err(|error| format!("proposal: {error:?}"))?;
    let applied = case
        .owner
        .borrow_mut()
        .apply_pending_group_popup_action()?
        .ok_or("missing operation")?;
    applied.binding_epoch?;
    Ok(applied.outcome?)
}
