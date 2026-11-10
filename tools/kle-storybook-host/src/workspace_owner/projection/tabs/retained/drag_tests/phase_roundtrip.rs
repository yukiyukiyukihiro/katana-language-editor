use super::support::{Case, Port, TestResult};
use crate::workspace_owner::pending_tab_action::PendingTabAction;
use crate::{
    TextReorderOutcome, WorkspaceCloseOutcome, WorkspaceTabOutcome, WorkspaceTabRejection,
};
use katana_ui_core::egui::text_command_surface::TabStripTabPlacement;
use std::path::PathBuf;

mod expected;
use expected::{initial_paths, paths, saved};

const SECOND_ACTION_NONCE: u64 = 3;

#[test]
fn actual_navigation_and_drag_ports_keep_drag_in_both_delivery_orders() -> TestResult {
    for drag_first in [false, true] {
        let mut case = Case::new()?;
        let before = initial_paths(&case);
        let mut port = case.issue()?;
        port.start(1)?;
        navigation_pair(&mut port, drag_first)?;
        assert!(matches!(
            case.owner.borrow().pending_tab_action.action,
            PendingTabAction::Reorder(_)
        ));
        assert_reorder_applied(&case)?;
        assert_eq!(
            paths(&case),
            vec![before[1].clone(), before[2].clone(), before[0].clone()]
        );
        assert_eq!(case.owner.borrow().view().raw_active_index, Some(2));
        saved(
            &case,
            &[before[1].clone(), before[2].clone(), before[0].clone()],
            2,
        )?;
        assert!(case.owner.borrow().view().groups.groups().is_empty());
        assert_eq!(std::fs::read_to_string(&case.path)?, "file 0\n");
        assert_eq!(std::fs::read_to_string(&before[2])?, "file 2\n");
    }
    Ok(())
}

#[test]
fn actual_trailing_close_and_drag_ports_keep_close_in_both_orders() -> TestResult {
    for drag_first in [false, true] {
        let mut case = Case::new()?;
        let before = initial_paths(&case);
        let mut port = case.issue()?;
        port.start(1)?;
        close_pair(&mut port, drag_first)?;
        assert!(matches!(
            case.owner.borrow().pending_tab_action.action,
            PendingTabAction::CloseDocument(_)
        ));
        assert_close_applied(&case)?;
        assert_eq!(paths(&case), vec![before[1].clone(), before[2].clone()]);
        saved(&case, &[before[1].clone(), before[2].clone()], 0)?;
        assert_eq!(std::fs::read_to_string(&case.path)?, "file 0\n");
        assert_eq!(std::fs::read_to_string(&before[2])?, "file 2\n");
    }
    Ok(())
}

#[test]
fn mismatched_checkpoint_source_never_reorders_another_document() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    port.start(1)?;
    port.finish(2, Some(TabStripTabPlacement::EndOfStrip))?;
    let before = paths(&case);
    let settings = std::fs::read(&case.settings)?;
    let generation = case.owner.borrow().tab_model_generation();
    tamper_source(&case)?;
    let result = case.owner.borrow_mut().apply_pending_tab_action()?;
    assert!(matches!(
        result,
        Some(WorkspaceTabOutcome::Rejected(
            WorkspaceTabRejection::OldProjection
        ))
    ));
    assert_eq!(paths(&case), before);
    assert_eq!(std::fs::read(&case.settings)?, settings);
    assert_eq!(case.owner.borrow().tab_model_generation(), generation);
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_tab_action()?
            .is_none()
    );
    Ok(())
}

fn navigation_pair(port: &mut Port, drag_first: bool) -> TestResult {
    if drag_first {
        port.finish(2, Some(TabStripTabPlacement::EndOfStrip))?;
        port.select_next_result(SECOND_ACTION_NONCE)
            .map_err(|error| format!("navigation: {error:?}"))?;
    } else {
        port.select_next_result(2)
            .map_err(|error| format!("navigation: {error:?}"))?;
        port.finish(SECOND_ACTION_NONCE, Some(TabStripTabPlacement::EndOfStrip))?;
    }
    Ok(())
}

fn close_pair(port: &mut Port, drag_first: bool) -> TestResult {
    if drag_first {
        port.finish(2, Some(TabStripTabPlacement::EndOfStrip))?;
        port.close(SECOND_ACTION_NONCE)?;
    } else {
        port.close(2)?;
        port.finish(SECOND_ACTION_NONCE, Some(TabStripTabPlacement::EndOfStrip))?;
    }
    Ok(())
}

fn assert_reorder_applied(case: &Case) -> TestResult {
    let result = case.owner.borrow_mut().apply_pending_tab_action()?;
    let Some(WorkspaceTabOutcome::ReorderReport(operation)) = result else {
        return Err("expected applied reorder report".into());
    };
    operation.binding_epoch?;
    let report = operation.outcome?;
    assert_eq!(report.model_outcome, TextReorderOutcome::MoveProcessed);
    assert!(!report.persistence?.has_failed());
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_tab_action()?
            .is_none()
    );
    Ok(())
}

fn assert_close_applied(case: &Case) -> TestResult {
    let result = case.owner.borrow_mut().apply_pending_tab_action()?;
    let Some(WorkspaceTabOutcome::Close(operation)) = result else {
        return Err("expected applied close report".into());
    };
    operation.binding_epoch?;
    assert_eq!(
        operation.outcome.outcome,
        WorkspaceCloseOutcome::Closed {
            path: Some(case.path.clone())
        }
    );
    let saved = operation
        .outcome
        .persistence
        .ok_or("missing close save report")??;
    assert!(!saved.has_failed());
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_tab_action()?
            .is_none()
    );
    Ok(())
}

fn tamper_source(case: &Case) -> TestResult {
    let mut owner = case.owner.borrow_mut();
    let PendingTabAction::Reorder(pending) = &mut owner.pending_tab_action.action else {
        return Err("missing pending reorder".into());
    };
    pending.plan.from = 1;
    Ok(())
}
