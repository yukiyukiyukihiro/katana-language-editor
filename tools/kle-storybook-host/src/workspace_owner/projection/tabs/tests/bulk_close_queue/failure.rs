use super::*;

#[test]
fn bulk_close_keeps_the_real_failed_settings_write_in_the_original_report() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let root = case.files[0].parent().ok_or("fixture root missing")?;
    let failed_settings = root.join("failed-settings");
    std::fs::create_dir(&failed_settings)?;
    case.owner.borrow_mut().context.store =
        crate::AppGroupStore::new(failed_settings.clone(), root.join("global.json"));
    queue_and_apply(&mut case, Bulk::All)?;
    assert!(case.owner.borrow().view().documents.is_empty());
    let records = case.log.drain();
    let [WorkspaceTabOutcome::Close(operation)] = records.as_slice() else {
        return Err("bulk failure report missing".into());
    };
    operation.binding_epoch?;
    let save = operation
        .outcome
        .persistence
        .as_ref()
        .ok_or("bulk save missing")?
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(save.has_failed());
    assert_failed_path(save, &failed_settings)?;
    let after = case.snapshot()?;
    assert_no_second_apply(&case, &after)
}

fn assert_failed_path(save: &crate::WorkspaceSaveReport, expected: &std::path::Path) -> TestResult {
    let settings = save
        .attempts
        .iter()
        .find(|attempt| attempt.stage == crate::SaveStage::SettingsWrite)
        .ok_or("settings write attempt missing")?;
    match &settings.outcome {
        crate::SaveOutcome::Failed(crate::SaveFailure::Io { path, .. }) => {
            assert_eq!(path, expected)
        }
        _ => return Err("real settings write error was hidden".into()),
    }
    Ok(())
}
