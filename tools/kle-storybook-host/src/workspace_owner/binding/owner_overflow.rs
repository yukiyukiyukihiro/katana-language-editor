use super::{ActiveBinding, WorkspaceOwnerFault};
use crate::workspace_owner::tests::{
    fixture::{C_SLOT, D_SLOT, Fixture},
    snapshot::OwnerSnapshot,
};
use crate::{DocumentSelectionOutcome, SelectionIntent};
use std::error::Error;

type TestResult = Result<(), Box<dyn Error>>;

pub(super) fn owner_overflow_rejects_without_mutation() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    prime_pending_state(&mut f)?;
    /* WHY: 桁あふれだけは実操作で到達不能な回数なので、binding子module内で初期値を固定する。 */
    f.owner.coordinator.owner_binding.epoch = u64::MAX;
    let stamp = f.owner.binding_stamp()?;
    assert!(f.owner.accepts_binding(&stamp)?);
    let result = f
        .owner
        .select_document(&f.paths[2], SelectionIntent::Foreground)?;
    assert!(matches!(
        result.outcome.outcome,
        DocumentSelectionOutcome::ReusedText
    ));
    assert_eq!(
        result.binding_epoch,
        Err(WorkspaceOwnerFault::EpochOverflow)
    );
    assert_eq!(f.owner.view().raw_active_index, Some(2));
    f.retained_original(0, 0)?;
    f.retained_original(1, 2)?;
    f.unchanged_hosts()?;
    assert_rejected(&mut f, &stamp)?;
    Ok(())
}

fn prime_pending_state(f: &mut Fixture) -> TestResult {
    let op = f.owner.add_group_and_open(
        "g",
        vec![
            f.directory.path().join("overflow-primer.md"),
            f.paths[C_SLOT].clone(),
            f.paths[D_SLOT].clone(),
        ],
    )?;
    op.binding_epoch?;
    op.outcome.save_before_open?;
    assert!(matches!(
        op.outcome.first.ok_or("missing failed primer")?.outcome,
        DocumentSelectionOutcome::ForegroundLoadFailed(_)
    ));
    let close = f.owner.request_close_document(0)?;
    assert_eq!(
        close.outcome.outcome,
        crate::WorkspaceCloseOutcome::PendingConfirmation { index: 0 }
    );
    f.owner.set_search_modal_open(true)?.binding_epoch?;
    f.owner
        .set_active_view_mode(crate::WorkspaceViewMode::Split)?
        .binding_epoch?;
    f.expected.raw = Some(2);
    f.expected.pending = &[C_SLOT, D_SLOT];
    Ok(())
}

fn assert_rejected(f: &mut Fixture, stamp: &super::WorkspaceBindingStamp) -> TestResult {
    let before = RejectionSnapshot::capture(f)?;
    assert!(matches!(
        f.owner.binding_stamp(),
        Err(WorkspaceOwnerFault::EpochOverflow)
    ));
    assert_eq!(
        f.owner.accepts_binding(stamp),
        Err(WorkspaceOwnerFault::EpochOverflow)
    );
    before.unchanged(f)?;
    assert!(matches!(
        f.owner.force_close_document(0),
        Err(WorkspaceOwnerFault::EpochOverflow)
    ));
    before.unchanged(f)?;
    assert!(matches!(
        f.owner.toggle_pin(0),
        Err(WorkspaceOwnerFault::EpochOverflow)
    ));
    before.unchanged(f)?;
    assert!(matches!(
        f.owner
            .select_document(&f.paths[0], SelectionIntent::Foreground),
        Err(WorkspaceOwnerFault::EpochOverflow)
    ));
    before.unchanged(f)?;
    reject_modal(f, &before)
}

fn reject_modal(f: &mut Fixture, before: &RejectionSnapshot) -> TestResult {
    assert!(matches!(
        f.owner.set_search_modal_open(true),
        Err(WorkspaceOwnerFault::EpochOverflow)
    ));
    before.unchanged(f)?;
    Ok(())
}

struct RejectionSnapshot {
    owner: OwnerSnapshot,
    binding: ActiveBinding,
    epoch: u64,
    fault: Option<WorkspaceOwnerFault>,
}

impl RejectionSnapshot {
    fn capture(f: &Fixture) -> Result<Self, Box<dyn Error>> {
        let clock = &f.owner.coordinator.owner_binding;
        Ok(Self {
            owner: OwnerSnapshot::capture(f)?,
            binding: clock.binding.clone(),
            epoch: clock.epoch,
            fault: clock.fault,
        })
    }

    fn unchanged(&self, f: &Fixture) -> TestResult {
        let clock = &f.owner.coordinator.owner_binding;
        assert_eq!(clock.epoch, self.epoch);
        assert_eq!(clock.fault, self.fault);
        assert!(clock.binding.same(&self.binding));
        self.owner.unchanged(f)
    }
}
