use super::{
    AppDomainError, AppTerminalFailure, ConsumerState, DeliveryFailure, Disposition,
    PrimaryFailure, StorybookRootError, TerminalBoundary, WorkspaceDiagnosticConsumer,
};
use std::sync::Arc;

impl WorkspaceDiagnosticConsumer {
    pub(super) fn finalize<T>(
        &mut self,
        result: Result<T, AppDomainError>,
        delivery: Option<DeliveryFailure>,
    ) -> Result<T, StorybookRootError> {
        match result {
            Ok(value) => self.finish_success(value, delivery),
            Err(domain) => Err(self.terminate(PrimaryFailure::Domain(domain), delivery)),
        }
    }

    pub(super) fn finish_success<T>(
        &mut self,
        value: T,
        delivery: Option<DeliveryFailure>,
    ) -> Result<T, StorybookRootError> {
        self.ensure_active()?;
        let fatal = self.first_fatal();
        if let Some(sample) = fatal {
            return Err(self.terminate(PrimaryFailure::EffectFault(sample), delivery));
        }
        if let Some(delivery) = delivery {
            return Err(self.terminate(PrimaryFailure::Delivery(delivery), None));
        }
        if let ConsumerState::Active(active) = &mut self.state {
            active.pending = TerminalBoundary::default();
        }
        Ok(value)
    }

    fn first_fatal(&self) -> Option<Arc<super::DiagnosticSample>> {
        match &self.state {
            ConsumerState::Active(active) => active
                .pending
                .samples
                .iter()
                .find(|sample| sample.disposition == Disposition::Fatal)
                .map(Arc::clone),
            ConsumerState::Terminal(_) => None,
        }
    }

    fn terminate(
        &mut self,
        primary: PrimaryFailure,
        secondary_delivery: Option<DeliveryFailure>,
    ) -> StorybookRootError {
        let active = match &mut self.state {
            ConsumerState::Terminal(error) => return StorybookRootError(Arc::clone(error)),
            ConsumerState::Active(active) => active,
        };
        let error = Arc::new(AppTerminalFailure {
            primary,
            secondary_delivery,
            boundary: std::mem::take(&mut active.pending),
            prior_latest_operation_failure: active.latest_operation_failure.take(),
        });
        self.state = ConsumerState::Terminal(Arc::clone(&error));
        StorybookRootError(error)
    }
}
