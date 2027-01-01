use super::{TAIL_LIMIT, TestResult, fixture::Fixture};
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, Disposition};
use kle_storybook_host::WorkspaceEffectOutcome;

pub(super) struct SinkMark {
    pub(super) deliveries: usize,
    pub(super) bytes: Vec<u8>,
}

#[derive(serde::Serialize)]
pub(super) struct AppliedDelivery {
    pub(super) applied: usize,
    pub(super) delivered_before: usize,
    pub(super) delivered_after: usize,
    pub(super) sink_before: usize,
    pub(super) sink_after: usize,
}

impl Fixture {
    pub(super) fn sink_mark(&self) -> TestResult<SinkMark> {
        Ok(SinkMark {
            deliveries: self.app.host.diagnostics.delivered_count(),
            bytes: std::fs::read(&self.sink)?,
        })
    }

    pub(super) fn assert_drained(&self) -> TestResult {
        self.assert_queues_empty()?;
        assert!(self.app.host.diagnostics.latest_failure().is_none());
        Ok(())
    }

    pub(super) fn assert_queues_empty(&self) -> TestResult {
        let diagnostics = &self.app.host.diagnostics;
        diagnostics.ensure_active()?;
        assert_eq!(diagnostics.pending_len(), 0);
        assert!(diagnostics.delivered().len() <= TAIL_LIMIT);
        /* WHY: 実showの後だけ空を確認し、consumerのeffect配送を代行しない。 */
        assert!(self.workspace()?.effects.drain().is_empty());
        Ok(())
    }

    pub(super) fn applied_delivery(
        &self,
        before: SinkMark,
        ticket: u64,
    ) -> TestResult<AppliedDelivery> {
        let diagnostics = &self.app.host.diagnostics;
        let after = diagnostics.delivered_count();
        assert_eq!(after, before.deliveries + 1);
        let samples = diagnostics.delivered();
        let sample = samples.last().ok_or("no delivered effect")?;
        assert_eq!(sample.disposition, Disposition::Observed);
        let applied = usize::from(
            matches!(&sample.record, DiagnosticRecord::Effect { frame, outcome }
            if *frame == ticket && matches!(outcome, WorkspaceEffectOutcome::Applied)),
        );
        assert_eq!(applied, 1);
        let mut expected = before.bytes.clone();
        expected.extend_from_slice(format!("{sample:?}\n").as_bytes());
        let actual = std::fs::read(&self.sink)?;
        assert_eq!(actual, expected);
        self.assert_drained()?;
        Ok(AppliedDelivery {
            applied,
            delivered_before: before.deliveries,
            delivered_after: after,
            sink_before: before.bytes.len(),
            sink_after: actual.len(),
        })
    }

    pub(super) fn assert_final_delivery(&self) -> TestResult<(usize, usize, usize)> {
        self.assert_drained()?;
        let diagnostics = &self.app.host.diagnostics;
        let count = diagnostics.delivered_count();
        assert!(count > self.initial_deliveries + TAIL_LIMIT);
        assert_eq!(diagnostics.delivered().len(), TAIL_LIMIT);
        let bytes = std::fs::read(&self.sink)?;
        assert_eq!(std::str::from_utf8(&bytes)?.lines().count(), count);
        Ok((count, diagnostics.delivered().len(), bytes.len()))
    }
}
