use super::{ConsumerState, DiagnosticSample, WorkspaceDiagnosticConsumer};
use std::sync::Arc;

impl WorkspaceDiagnosticConsumer {
    pub(crate) fn pending_len(&self) -> usize {
        match &self.state {
            ConsumerState::Active(active) => {
                active.pending.samples.len() - active.pending.acked_prefix
            }
            ConsumerState::Terminal(error) => {
                error.boundary.samples.len() - error.boundary.acked_prefix
            }
        }
    }

    pub(crate) fn delivered(&self) -> Vec<&DiagnosticSample> {
        match &self.state {
            ConsumerState::Active(active) => {
                active.delivered_tail.iter().map(Arc::as_ref).collect()
            }
            ConsumerState::Terminal(error) => error.boundary.samples[..error.boundary.acked_prefix]
                .iter()
                .map(Arc::as_ref)
                .collect(),
        }
    }

    pub(crate) fn delivered_count(&self) -> usize {
        match &self.state {
            ConsumerState::Active(active) => active.delivered_count,
            ConsumerState::Terminal(error) => error.boundary.acked_prefix,
        }
    }

    pub(crate) fn latest_failure(&self) -> Option<&DiagnosticSample> {
        match &self.state {
            ConsumerState::Active(active) => active.latest_operation_failure.as_deref(),
            ConsumerState::Terminal(error) => error.latest_failure().map(Arc::as_ref),
        }
    }
}
