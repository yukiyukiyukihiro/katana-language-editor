use super::evidence::{CopyFrame, FrameEvidence, Selection};
use super::{TEXT, TestResult, fixture::Fixture};
use super::{frame::FrameObservation, grant::NativeGrant, input};

impl Fixture {
    pub(super) fn copy_round(
        &mut self,
        grant: &NativeGrant,
        index: usize,
    ) -> TestResult<FrameEvidence> {
        let selection = self.select_round(index)?;
        self.copy_selected(grant, index, selection.ticket)
    }

    fn copy_selected(
        &mut self,
        grant: &NativeGrant,
        index: usize,
        selection_frame: u64,
    ) -> TestResult<FrameEvidence> {
        let before = self.snapshot()?;
        let expected = if index.is_multiple_of(2) { TEXT } else { "c" };
        assert_eq!(before.selected_text()?, expected);
        let sentinel_verified = grant.seed(index)?;
        let delivery = self.sink_mark()?;
        let copied = self.frame(vec![egui::Event::Copy])?;
        let applied = self.applied_delivery(delivery, copied.ticket)?;
        let copy_verified = grant.readback(expected.as_bytes())?;
        let after = self.snapshot()?;
        let checks = before.copy_checks(&after, sentinel_verified, copy_verified);
        Ok(FrameEvidence {
            frame_index: index,
            selection_frame,
            copy: CopyFrame::observe(&copied, before.binding_epoch),
            selection: Selection::observe(&before)?,
            delivery: applied,
            checks,
        })
    }

    fn select_round(&mut self, index: usize) -> TestResult<FrameObservation> {
        if index.is_multiple_of(2) {
            self.selection_frame(input::primary_a(), 0, TEXT.len())
        } else {
            self.selection_frame(input::end(), TEXT.len(), TEXT.len())?;
            self.selection_frame(input::shift_left(), TEXT.len(), TEXT.len() - 1)
        }
    }

    fn selection_frame(
        &mut self,
        events: Vec<egui::Event>,
        anchor: usize,
        focus: usize,
    ) -> TestResult<FrameObservation> {
        let before = self.snapshot()?;
        let delivery = self.sink_mark()?;
        let frame = self.frame(events)?;
        self.applied_delivery(delivery, frame.ticket)?;
        before.assert_selection_change(self.snapshot()?, anchor, focus)?;
        Ok(frame)
    }
}
