use super::super::{TestResult, fixture::Fixture, frame::FrameObservation};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Frame {
    pub(super) ticket: u64,
    passes: usize,
    root_identity: String,
    presentation_revision: u64,
    state_revision: u64,
    binding_epoch: u64,
    consumed_once: bool,
    event_cardinality: usize,
    record_hash: String,
    accessibility_snapshot_hash: String,
    target_node: u64,
    focused_node: u64,
}

impl Frame {
    pub(super) fn observe(fixture: &Fixture, frame: FrameObservation) -> TestResult<Self> {
        assert_eq!(frame.passes, 1);
        let receipt = &frame.receipt;
        let target = frame.focus.target()?;
        frame.focus.assert_focused(target)?;
        assert!(receipt.event_cardinality() > 0);
        Ok(Self {
            ticket: frame.ticket,
            passes: frame.passes,
            root_identity: receipt.root_identity().to_owned(),
            presentation_revision: receipt.presentation_revision(),
            state_revision: receipt.state_revision(),
            binding_epoch: fixture.owner.try_borrow()?.view().binding_epoch?,
            consumed_once: receipt.consumed_once(),
            event_cardinality: receipt.event_cardinality(),
            record_hash: receipt.record_hash().to_owned(),
            accessibility_snapshot_hash: receipt.accessibility_snapshot_hash().to_owned(),
            target_node: target.0,
            focused_node: frame.focus.focused_node().0,
        })
    }

    pub(super) fn follows(&self, earlier: &Self) {
        assert!(self.ticket > earlier.ticket);
        assert_eq!(self.root_identity, earlier.root_identity);
        assert_eq!(self.binding_epoch, earlier.binding_epoch);
        assert_eq!(self.target_node, earlier.target_node);
        assert_eq!(self.focused_node, earlier.focused_node);
    }
}
