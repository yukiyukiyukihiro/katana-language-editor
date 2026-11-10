#![cfg(test)]

use super::{TabDragAdmission, TabDragAdmissionError as Error, TabDragTerminal as Terminal};

type Checkpoint = (String, u64);

fn checkpoint(generation: u64) -> Checkpoint {
    ("same model".into(), generation)
}

#[test]
fn start_and_finish_are_single_use() {
    let value = checkpoint(1);
    let mut admission = TabDragAdmission::new(value.clone());
    let cut = admission.cut();
    assert_eq!(admission.finish(cut, Some(&value)), Err(Error::NotStarted));
    assert_eq!(admission.start(cut, &value), Ok(()));
    assert_eq!(admission.start(cut, &value), Err(Error::AlreadyStarted));
    assert_eq!(
        admission.finish(cut, Some(&value)),
        Ok(Terminal::Ready(value.clone()))
    );
    assert_eq!(admission.finish(cut, Some(&value)), Err(Error::Completed));
    assert_eq!(admission.start(cut, &value), Err(Error::Completed));
}

#[test]
fn mismatched_start_burns_cut_even_when_value_returns() {
    let value = checkpoint(1);
    let mut admission = TabDragAdmission::new(value.clone());
    let cut = admission.cut();
    assert_eq!(
        admission.start(cut, &checkpoint(2)),
        Err(Error::CheckpointMismatch)
    );
    assert_eq!(admission.start(cut, &value), Err(Error::Completed));
    assert_eq!(admission.finish(cut, Some(&value)), Err(Error::Completed));
}

#[test]
fn wrong_cut_does_not_consume_start_or_finish() {
    let value = checkpoint(1);
    let mut admission = TabDragAdmission::new(value.clone());
    let other = TabDragAdmission::new(value.clone());
    let cut = admission.cut();
    let wrong = other.cut();
    assert_ne!(cut, wrong);
    assert_eq!(admission.start(wrong, &value), Err(Error::WrongCut));
    assert_eq!(admission.cancel(wrong), Err(Error::WrongCut));
    assert_eq!(admission.start(cut, &value), Ok(()));
    assert_eq!(admission.finish(wrong, Some(&value)), Err(Error::WrongCut));
    assert_eq!(admission.cancel(wrong), Err(Error::WrongCut));
    assert_eq!(
        admission.finish(cut, Some(&value)),
        Ok(Terminal::Ready(value))
    );
}

#[test]
fn changed_generation_revokes_finish_and_consumes_it() {
    let value = checkpoint(1);
    let mut admission = TabDragAdmission::new(value.clone());
    let cut = admission.cut();
    assert_eq!(admission.start(cut, &value), Ok(()));
    assert_eq!(
        admission.finish(cut, Some(&checkpoint(2))),
        Ok(Terminal::Revoked)
    );
    assert_eq!(admission.finish(cut, Some(&value)), Err(Error::Completed));
}

#[test]
fn missing_checkpoint_revokes_finish() {
    let value = checkpoint(1);
    let mut admission = TabDragAdmission::new(value.clone());
    let cut = admission.cut();
    assert_eq!(admission.start(cut, &value), Ok(()));
    assert_eq!(admission.finish(cut, None), Ok(Terminal::Revoked));
    assert_eq!(admission.finish(cut, Some(&value)), Err(Error::Completed));
}

#[test]
fn cancel_needs_no_owner_and_is_idempotent_in_every_phase() {
    let value = checkpoint(1);
    let mut issued = TabDragAdmission::new(value.clone());
    let issued_cut = issued.cut();
    assert_eq!(issued.cancel(issued_cut), Ok(()));
    assert_eq!(issued.cancel(issued_cut), Ok(()));
    assert_eq!(issued.start(issued_cut, &value), Err(Error::Completed));
    let mut started = {
        let owner_checkpoint = checkpoint(2);
        let mut admission = TabDragAdmission::new(owner_checkpoint.clone());
        assert_eq!(admission.start(admission.cut(), &owner_checkpoint), Ok(()));
        admission
    };
    let cut = started.cut();
    assert_eq!(started.cancel(cut), Ok(()));
    assert_eq!(started.cancel(cut), Ok(()));
    assert_eq!(started.finish(cut, None), Err(Error::Completed));
}

#[test]
fn old_cut_cannot_cancel_new_admission() {
    let value = checkpoint(1);
    let mut old = TabDragAdmission::new(value.clone());
    let mut new = TabDragAdmission::new(value.clone());
    let old_cut = old.cut();
    let new_cut = new.cut();
    assert_eq!(old.start(old_cut, &value), Ok(()));
    assert_eq!(new.start(new_cut, &value), Ok(()));
    assert_eq!(new.cancel(old_cut), Err(Error::WrongCut));
    assert_eq!(old.cancel(old_cut), Ok(()));
    assert_eq!(
        new.finish(new_cut, Some(&value)),
        Ok(Terminal::Ready(value))
    );
}
