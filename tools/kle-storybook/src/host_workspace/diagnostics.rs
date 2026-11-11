mod classify;
mod delivery;
mod finalize;
mod record;
mod terminal;
use crate::root_runtime::AppDomainError;
pub(crate) use record::{DiagnosticRecord, DiagnosticSample, Disposition};
use std::{collections::VecDeque, io::Write, sync::Arc};
pub(crate) use terminal::{
    AppTerminalFailure, DeliveryFailure, DeliveryPhase, PrimaryFailure, StorybookRootError,
    TerminalBoundary,
};

const DELIVERED_TAIL_LIMIT: usize = 32;

#[derive(Default)]
struct ActiveDiagnostics {
    pending: TerminalBoundary,
    delivered_tail: VecDeque<Arc<DiagnosticSample>>,
    latest_operation_failure: Option<Arc<DiagnosticSample>>,
    delivered_count: usize,
}

enum ConsumerState {
    Active(ActiveDiagnostics),
    Terminal(Arc<AppTerminalFailure>),
}

pub(crate) struct WorkspaceDiagnosticConsumer {
    writer: Box<dyn Write>,
    state: ConsumerState,
}

impl WorkspaceDiagnosticConsumer {
    pub(crate) fn new(writer: Box<dyn Write>) -> Self {
        Self {
            writer,
            state: ConsumerState::Active(ActiveDiagnostics::default()),
        }
    }

    pub(crate) fn ensure_active(&self) -> Result<(), StorybookRootError> {
        match &self.state {
            ConsumerState::Active(_) => Ok(()),
            ConsumerState::Terminal(error) => Err(StorybookRootError(Arc::clone(error))),
        }
    }

    pub(crate) fn boundary<T>(
        &mut self,
        records: Vec<DiagnosticRecord>,
        operation: impl FnOnce() -> Result<T, AppDomainError>,
    ) -> Result<T, StorybookRootError> {
        self.ensure_active()?;
        self.begin(records);
        let delivery = self.deliver();
        if delivery.is_some() || self.has_fatal() {
            self.finish_success((), delivery)?;
        }
        self.finalize(operation(), None)
    }

    pub(crate) fn complete<T>(
        &mut self,
        records: Vec<DiagnosticRecord>,
        result: Result<T, AppDomainError>,
    ) -> Result<T, StorybookRootError> {
        self.ensure_active()?;
        self.begin(records);
        let delivery = self.deliver();
        self.finalize(result, delivery)
    }

    fn begin(&mut self, records: Vec<DiagnosticRecord>) {
        if let ConsumerState::Active(active) = &mut self.state {
            active.pending = TerminalBoundary {
                samples: records
                    .into_iter()
                    .map(DiagnosticSample::new)
                    .map(Arc::new)
                    .collect(),
                acked_prefix: 0,
            };
        }
    }

    fn has_fatal(&self) -> bool {
        match &self.state {
            ConsumerState::Active(active) => active
                .pending
                .samples
                .iter()
                .any(|sample| sample.disposition == Disposition::Fatal),
            ConsumerState::Terminal(_) => true,
        }
    }
}

#[cfg(test)]
#[path = "diagnostics_tests.rs"]
mod tests;

#[cfg(test)]
mod observations;
