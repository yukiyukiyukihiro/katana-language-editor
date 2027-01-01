use super::*;

pub(super) fn assert_single_group_save(case: &Case) -> TestResult {
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Ungroup { id }),
        WorkspaceTabOutcome::Group(operation),
    ] = records.as_slice()
    else {
        return Err("expected queued ungroup followed by one actual operation".into());
    };
    assert_eq!(id, "g");
    operation.binding_epoch?;
    let report = operation
        .outcome
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(!report.attempts.is_empty());
    Ok(())
}

pub(super) fn assert_close_report(case: &Case) -> TestResult {
    assert!(matches!(case.log.drain().as_slice(), [
        WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Close { id }),
        WorkspaceTabOutcome::Group(crate::WorkspaceOperation { outcome: Ok(report), .. })
    ] if id == "g" && !report.attempts.is_empty()));
    Ok(())
}

pub(super) fn assert_failed_save(case: &Case) -> TestResult {
    match case.log.drain().as_slice() {
        [
            WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Ungroup { id }),
            WorkspaceTabOutcome::Group(crate::WorkspaceOperation {
                outcome: Ok(report),
                ..
            }),
        ] => {
            assert_eq!(id, "g");
            assert!(report.attempts.iter().any(|attempt| {
                attempt.stage == crate::SaveStage::SettingsWrite
                    && matches!(&attempt.outcome, crate::SaveOutcome::Failed(_))
            }));
        }
        _ => return Err("typed group save report with failed attempt missing".into()),
    }
    Ok(())
}
