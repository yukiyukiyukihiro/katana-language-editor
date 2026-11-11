use super::{TestResult, ax::FocusObservation, fixture::Fixture, input};
use katana_language_editor_egui::KucRootBindingReceipt;
use std::rc::Rc;

pub(super) struct FrameObservation {
    pub(super) ticket: u64,
    pub(super) passes: usize,
    pub(super) receipt: KucRootBindingReceipt,
    pub(super) focus: FocusObservation,
}

impl Fixture {
    pub(super) fn frame(&mut self, events: Vec<egui::Event>) -> TestResult<FrameObservation> {
        let frame = self.common_frame(events)?;
        self.assert_drained()?;
        Ok(frame)
    }

    pub(super) fn common_frame(
        &mut self,
        events: Vec<egui::Event>,
    ) -> TestResult<FrameObservation> {
        assert!(self.receipts.take()?.is_empty());
        let ticket = self.context.cumulative_frame_nr();
        let polls = self.workspace()?.reports.claimed_count;
        let rendered = self.app.frames_rendered;
        let (passes, focus) = self.render_frame(events)?;
        if let Some(target) = self.focused_target {
            focus.assert_focused(target)?;
        }
        self.assert_frame_progress(ticket, polls, rendered)?;
        let receipts = self.receipts.take()?;
        assert_eq!(receipts.len(), 1);
        self.assert_receipts(&receipts)?;
        let receipt = receipts.last().ok_or("real app did not render")?.clone();
        self.assert_queues_empty()?;
        Ok(FrameObservation {
            ticket,
            passes,
            receipt,
            focus,
        })
    }

    fn render_frame(&mut self, events: Vec<egui::Event>) -> TestResult<(usize, FocusObservation)> {
        let mut passes = 0;
        let mut output = self.context.run_ui(input::raw(events), |ui| {
            passes += 1;
            self.app.advance_native(ui.ctx());
            self.app.render_interactive(ui);
        });
        output.textures_delta.clear();
        self.app.coordinator.flush_on_exit(&mut self.app.host)?;
        crate::window::take_lifecycle_error(&self.app.lifecycle_error)?;
        Ok((passes, FocusObservation::capture(&output)?))
    }

    fn assert_frame_progress(&self, ticket: u64, polls: usize, rendered: usize) -> TestResult {
        assert_eq!(self.context.cumulative_frame_nr(), ticket + 1);
        assert_eq!(self.workspace()?.reports.claimed_count, polls + 1);
        assert_eq!(self.app.frames_rendered, rendered + 1);
        assert!(Rc::ptr_eq(&self.owner, &self.workspace()?.owner));
        Ok(())
    }

    fn assert_receipts(&mut self, receipts: &[KucRootBindingReceipt]) -> TestResult {
        for receipt in receipts {
            assert!(receipt.consumed_once());
            assert!(!receipt.record_hash().is_empty());
            assert!(!receipt.accessibility_snapshot_hash().is_empty());
            match &self.root_identity {
                Some(identity) => assert_eq!(receipt.root_identity(), identity),
                None => self.root_identity = Some(receipt.root_identity().to_owned()),
            }
        }
        Ok(())
    }
}
