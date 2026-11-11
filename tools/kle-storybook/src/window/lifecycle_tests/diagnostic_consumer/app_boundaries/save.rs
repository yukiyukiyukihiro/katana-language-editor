use super::save_fixture::RejectedSave;
use super::{AppCase, INITIAL, INSERTED, TestResult, input};

#[test]
fn app_text_input_requires_final_selection_notification_regression_integration() -> TestResult {
    let mut case = AppCase::new()?;
    case.select_all_text()?;
    let edit = egui::RawInput {
        events: vec![egui::Event::Text(INSERTED.into())],
        ..input()
    };
    case.successful(edit)?;
    let edited = case.active_state()?;
    assert!(edited.dirty);
    assert_eq!(edited.text, INSERTED);
    assert_eq!(edited.selection.anchor, INSERTED.len());
    assert_eq!(edited.selection.focus, INSERTED.len());
    assert_eq!(std::fs::read_to_string(case.document())?, INITIAL);
    Ok(())
}

#[test]
fn app_real_save_fs_rejection_then_save_recovery_keeps_latest_typed_failure_integration()
-> TestResult {
    let mut save = RejectedSave::new()?;
    save.recover()?;
    save.case.successful(input())?;
    save.assert_saved()
}

#[test]
fn app_real_save_rejection_status_ax_original_notice_then_same_root_ready_integration() -> TestResult
{
    let mut save = RejectedSave::new()?;
    let shown = save.case.successful(input())?;
    shown.assert_status(&save.notice);
    save.recover()?;
    let recovered = save.case.successful(input())?;
    recovered.assert_status("Ready");
    recovered.assert_no_status(&save.notice);
    save.assert_saved()
}
