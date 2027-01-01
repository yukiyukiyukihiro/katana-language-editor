use super::*;
use crate::workspace_owner::pending_tab_action::TabActionPhase;
use crate::{GroupLifecycleAction as Action, WorkspaceBulkClose};

fn reset(case: &mut Case, queue: impl FnOnce(&mut WorkspaceAppOwner)) {
    let mut owner = case.owner.borrow_mut();
    owner.pending_tab_action.phase = Some(TabActionPhase::TrailingClose);
    queue(&mut owner);
    assert!(owner.pending_tab_action.phase.is_none());
}

#[test]
fn component_direct_queue_entrances_reset_phase() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let path = case.files[1].clone();
    reset(&mut case, |o| o.queue_tab_selection(path.clone()));
    reset(&mut case, |o| assert!(o.queue_tab_pin(0)));
    reset(&mut case, |o| assert!(o.queue_tab_close(0)));
    reset(&mut case, |o| {
        assert!(o.queue_tab_bulk_close(WorkspaceBulkClose::All))
    });
    reset(&mut case, |o| o.queue_tab_restore());
    reset(&mut case, |o| o.queue_tab_group_creation(path.clone()));
    reset(&mut case, |o| {
        o.queue_tab_group_add("g".into(), path.clone())
    });
    reset(&mut case, |o| o.queue_tab_group_removal(path.clone()));
    reset(&mut case, |o| o.queue_group_collapse("g".into()));
    reset(&mut case, |o| {
        assert!(
            o.queue_group_popup_action(Action::Close { id: "g".into() })
                .is_ok()
        )
    });
    Ok(())
}

#[test]
fn component_failed_direct_queues_keep_phase_and_candidate() -> TestResult {
    let case = Case::new(Some(0), false)?;
    let path = case.files[1].clone();
    let mut owner = case.owner.borrow_mut();
    owner.queue_tab_selection(path.clone());
    owner.pending_tab_action.phase = Some(TabActionPhase::Navigation);
    assert!(!owner.queue_tab_pin(usize::MAX));
    assert!(!owner.queue_tab_close(usize::MAX));
    assert!(!owner.queue_tab_bulk_close(WorkspaceBulkClose::Others(usize::MAX)));
    assert!(
        owner
            .queue_group_popup_action(Action::ToggleCollapse { id: "g".into() })
            .is_err()
    );
    assert_eq!(owner.pending_tab_selection(), Some(path.as_path()));
    assert!(matches!(
        owner.pending_tab_action.phase,
        Some(TabActionPhase::Navigation)
    ));
    Ok(())
}

#[test]
fn component_all_phase_ranks_survive_reverse_delivery() -> TestResult {
    let case = Case::new(Some(0), false)?;
    let mut owner = case.owner.borrow_mut();
    for (high, low) in [
        (TabActionPhase::TrailingClose, TabActionPhase::Drag),
        (TabActionPhase::Drag, TabActionPhase::Navigation),
        (TabActionPhase::Navigation, TabActionPhase::Strip),
    ] {
        owner.queue_tab_selection(case.files[0].clone());
        owner.pending_tab_action.phase = Some(high);
        let old = owner.pending_tab_action.clone();
        owner.queue_tab_selection(case.files[1].clone());
        let outcome = super::super::super::arbitration::resolve(
            &mut owner,
            old,
            low,
            WorkspaceTabOutcome::SelectionQueued(case.files[1].clone()),
        );
        assert!(matches!(outcome, WorkspaceTabOutcome::Unchanged));
        assert_eq!(owner.pending_tab_selection(), Some(case.files[0].as_path()));
        assert!(owner.pending_tab_action.phase == Some(high));
    }
    Ok(())
}
