use super::support::{Case, TestResult};
use katana_ui_core::egui::text_command_surface::TabStripTabPlacement;

#[test]
fn drag_nonce_cannot_be_reused_for_ordinary_operation_on_new_lease() -> TestResult {
    let mut case = Case::new()?;
    let mut old = case.issue()?;
    old.start(1)?;
    let mut current = case.issue()?;
    assert!(current.select_next_result(1).is_err());
    Ok(())
}

#[test]
fn finish_nonce_cannot_be_reused_for_ordinary_operation_on_new_lease() -> TestResult {
    let mut case = Case::new()?;
    let mut old = case.issue()?;
    old.start(1)?;
    old.finish(2, Some(TabStripTabPlacement::EndOfStrip))?;
    let mut next = case.issue()?;
    assert!(next.select_next_result(2).is_err());
    Ok(())
}

#[test]
fn ordinary_nonce_cannot_be_reused_for_drag_on_new_lease() -> TestResult {
    let mut case = Case::new()?;
    let mut old = case.issue()?;
    old.select_next_result(1)
        .map_err(|error| format!("navigation: {error:?}"))?;
    let mut current = case.issue()?;
    assert!(current.start_result(1).is_err());
    assert!(case.owner.borrow().last_accepted_tab_drag_cut.is_none());
    current.start(2)?;
    Ok(())
}

#[test]
fn stale_ordinary_failure_consumes_the_session_nonce() -> TestResult {
    let mut case = Case::new()?;
    let mut old = case.issue()?;
    let mut current = case.issue()?;
    assert!(old.select_next_result(20).is_err());
    assert!(current.select_next_result(20).is_err());
    assert!(case.owner.borrow().pending_tab_selection().is_none());
    Ok(())
}

#[test]
fn ordinary_navigation_is_queued_and_nonce_survives_reissue() -> TestResult {
    let mut case = Case::new()?;
    let mut old = case.issue()?;
    old.select_next_result(10)
        .map_err(|error| format!("navigation: {error:?}"))?;
    assert!(case.owner.borrow().pending_tab_selection().is_some());
    let mut current = case.issue()?;
    assert!(current.select_next_result(10).is_err());
    assert!(case.owner.borrow().pending_tab_selection().is_some());
    current
        .select_next_result(11)
        .map_err(|error| format!("navigation: {error:?}"))?;
    assert!(case.owner.borrow().pending_tab_selection().is_some());
    Ok(())
}

#[test]
fn ordinary_rejected_delivery_still_consumes_session_nonce() -> TestResult {
    let mut case = Case::new()?;
    let mut old = case.issue()?;
    assert!(old.select_next_wrong_correlation(12).is_err());
    let mut current = case.issue()?;
    assert!(current.select_next_result(12).is_err());
    assert!(case.owner.borrow().pending_tab_selection().is_none());
    Ok(())
}

#[test]
fn rejected_drag_start_consumes_session_nonce_without_starting() -> TestResult {
    let mut case = Case::new()?;
    let mut old = case.issue()?;
    assert!(old.start_wrong_correlation(14).is_err());
    let mut current = case.issue()?;
    assert!(current.select_next_result(14).is_err());
    assert!(case.owner.borrow().last_accepted_tab_drag_cut.is_none());
    assert!(case.owner.borrow().pending_tab_selection().is_none());
    Ok(())
}
