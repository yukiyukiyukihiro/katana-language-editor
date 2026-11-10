#![cfg(test)]

use super::{Case, Kind, TestResult};

#[test]
fn authorized_queued_recolor_advances_model_generation_once() -> TestResult {
    let mut case = Case::new()?;
    let generation = case.owner.borrow().tab_model_generation();
    case.forward(1, case.operation(Kind::Recolor))
        .map_err(|error| format!("proposal: {error:?}"))?;
    assert_eq!(case.owner.borrow().tab_model_generation(), generation);
    let applied = case
        .owner
        .borrow_mut()
        .apply_pending_group_popup_action()?
        .ok_or("missing queued recolor")?;
    applied.binding_epoch?;
    assert!(!applied.outcome?.has_failed());
    let applied_generation = case.owner.borrow().tab_model_generation();
    assert_ne!(applied_generation, generation);
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_group_popup_action()?
            .is_none()
    );
    assert_eq!(
        case.owner.borrow().tab_model_generation(),
        applied_generation
    );
    Ok(())
}
