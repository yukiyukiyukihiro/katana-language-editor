use super::{TestResult, frame::FrameObservation, snapshot::Snapshot};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct FrameEvidence {
    pub(super) frame_index: usize,
    pub(super) selection_frame: u64,
    pub(super) copy: CopyFrame,
    pub(super) selection: Selection,
    pub(super) delivery: super::diagnostics::AppliedDelivery,
    pub(super) checks: CopyChecks,
}

#[derive(Serialize)]
pub(super) struct CopyFrame {
    pub(super) ticket: u64,
    passes: usize,
    pub(super) root_identity: String,
    presentation_revision: u64,
    state_revision: u64,
    pub(super) binding_epoch: u64,
    pub(super) consumed_once: bool,
    pub(super) event_cardinality: usize,
}

#[derive(Serialize)]
pub(super) struct Selection {
    anchor: usize,
    focus: usize,
    text: String,
}

#[derive(Serialize)]
pub(super) struct CopyChecks {
    pub(super) sentinel_verified: bool,
    pub(super) copy_verified: bool,
    pub(super) state_unchanged: bool,
    pub(super) filesystem_unchanged: bool,
}

impl CopyFrame {
    pub(super) fn observe(frame: &FrameObservation, binding_epoch: u64) -> Self {
        let receipt = &frame.receipt;
        Self {
            ticket: frame.ticket,
            passes: frame.passes,
            root_identity: receipt.root_identity().into(),
            presentation_revision: receipt.presentation_revision(),
            state_revision: receipt.state_revision(),
            binding_epoch,
            consumed_once: receipt.consumed_once(),
            event_cardinality: receipt.event_cardinality(),
        }
    }
}

impl Selection {
    pub(super) fn observe(snapshot: &Snapshot) -> TestResult<Self> {
        Ok(Self {
            anchor: snapshot.document.selection.anchor(),
            focus: snapshot.document.selection.focus(),
            text: snapshot.selected_text()?.into(),
        })
    }
}

impl FrameEvidence {
    pub(super) fn validate(&self, first: &Self, previous: Option<&Self>) -> TestResult {
        assert_eq!(self.copy.root_identity, first.copy.root_identity);
        assert_eq!(self.copy.binding_epoch, first.copy.binding_epoch);
        assert!(self.selection_frame < self.copy.ticket);
        assert!(self.copy.consumed_once && self.copy.event_cardinality > 0);
        assert_eq!(self.delivery.applied, 1);
        assert_eq!(
            self.delivery.delivered_after,
            self.delivery.delivered_before + 1
        );
        assert!(self.delivery.sink_after > self.delivery.sink_before);
        assert!(self.checks.sentinel_verified && self.checks.copy_verified);
        assert!(self.checks.state_unchanged && self.checks.filesystem_unchanged);
        if let Some(previous) = previous {
            assert!(previous.copy.ticket < self.selection_frame);
        }
        Ok(())
    }
}
