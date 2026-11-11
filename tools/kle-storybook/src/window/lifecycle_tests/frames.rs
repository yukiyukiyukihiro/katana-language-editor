use super::{Fixture, TestResult, input};
use crate::host_types_runtime::host_workspace::WorkspacePollReport;
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use std::path::PathBuf;

impl Fixture {
    pub(super) fn frame(&mut self, context: &egui::Context, discard: bool) -> TestResult<Vec<u64>> {
        let mut tickets = Vec::new();
        let output = context.run_ui(input(), |ui| {
            self.app.advance_native(ui.ctx());
            self.app.render_interactive(ui);
            tickets.push(ui.ctx().cumulative_frame_nr());
            if discard && tickets.len() == 1 {
                ui.ctx().request_discard("same ticket must not poll twice");
            }
        });
        let repaint_delay = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .ok_or("root viewport")?
            .repaint_delay;
        output.drop_without_applying_deltas();
        let _logic = context.run_logic(&input(), |ctx| self.app.advance_native(ctx));
        if self.popped()?.last().is_some_and(Option::is_some) {
            assert_eq!(repaint_delay, std::time::Duration::ZERO);
        }
        let error = self.app.lifecycle_error.lock();
        assert!(matches!(&error, Ok(slot) if slot.is_none()), "{error:?}");
        drop(error);
        assert_eq!(self.poll_samples()?.last().ok_or("poll")?.frame, tickets[0]);
        Ok(tickets)
    }

    pub(super) fn poll_count(&self) -> usize {
        self.app
            .host
            .workspace
            .as_ref()
            .map_or(0, |workspace| workspace.reports.claimed_count)
    }

    pub(super) fn popped(&self) -> TestResult<Vec<Option<PathBuf>>> {
        self.poll_samples()?
            .into_iter()
            .map(|report| {
                Ok(report
                    .operation
                    .as_ref()
                    .map_err(|error| *error)?
                    .outcome
                    .popped
                    .clone())
            })
            .collect()
    }

    pub(super) fn assert_last_repaint(&self, expected: bool) -> TestResult {
        let samples = self.poll_samples()?;
        let last = samples.last().ok_or("poll report")?;
        assert_eq!(last.repaint_requested, expected);
        assert_eq!(
            last.operation
                .as_ref()
                .map_err(|error| *error)?
                .outcome
                .repaint_required,
            expected
        );
        Ok(())
    }

    pub(super) fn poll_samples(&self) -> TestResult<Vec<&WorkspacePollReport>> {
        let reports = &self.app.host.workspace.as_ref().ok_or("workspace")?.reports;
        let mut samples: Vec<_> = self
            .app
            .host
            .diagnostics
            .delivered()
            .into_iter()
            .filter_map(|sample| match &sample.record {
                DiagnosticRecord::Poll(report) => Some(report),
                _ => None,
            })
            .chain(reports.last_empty.iter())
            .collect();
        samples.sort_by_key(|report| report.frame);
        Ok(samples)
    }
}
