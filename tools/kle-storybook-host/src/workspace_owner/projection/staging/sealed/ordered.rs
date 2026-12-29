use super::super::{PendingInput, WorkspaceEffectScope};
use super::{BoundObservedRuntime, OrderedStage, Source, restore};
use crate::{
    CompleteRuntimeError as Error, HostError, WorkspaceProjectionError,
    event_batch::EventBatch,
    history_input::{HistoryRestoreInput, ordered::OrderedPlan},
};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease as Lease;
use std::rc::Rc;

impl Source {
    pub(super) fn attach_ordered(
        &self,
        lease: Lease,
        stage: &Rc<OrderedStage>,
    ) -> Result<Lease, WorkspaceProjectionError> {
        let Some((binding, _)) = self.active else {
            return Ok(lease);
        };
        let owner = self
            .provider
            .owner
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        let host = owner
            .coordinator
            .active_host()
            .ok_or(WorkspaceProjectionError::MissingActiveHost)?;
        stage
            .attach(lease, host, binding, self.projection)
            .map_err(Into::into)
    }

    fn idle_scope(&self) -> Result<WorkspaceEffectScope, Error> {
        let owner = self
            .provider
            .owner
            .try_borrow()
            .map_err(|_| Error::Projection(WorkspaceProjectionError::OwnerBorrow))?;
        Ok(self
            .provider
            .effect_scope(&owner, &self.stamp, self.projection))
    }
}

impl BoundObservedRuntime<'_> {
    pub(super) fn complete_ordered(&mut self, plan: OrderedPlan) -> Result<(), Error> {
        let (binding, _) = self.source.active.ok_or(Error::InvalidObservation)?;
        let observation = self.observation(binding);
        let mut effect = self.effect.take();
        let batch = match effect.as_mut() {
            Some(item) => match item.input.take() {
                Some(PendingInput::Document(batch)) => batch,
                _ => return Err(Error::Effect),
            },
            None => EventBatch::empty(),
        };
        let prepared = plan.finish(batch, observation).map_err(failure)?;
        let input = HistoryRestoreInput::Ordered(Box::new(prepared));
        self.restore_ordered(binding, input, effect)
    }

    fn restore_ordered(
        &mut self,
        binding: crate::HistoryBinding,
        input: HistoryRestoreInput,
        effect: Option<super::PendingDocumentEffect>,
    ) -> Result<(), Error> {
        let (scope, delivery) = match &effect {
            Some(item) => (
                item.cancellation.scope.clone(),
                item.cancellation
                    .claim_history()
                    .map_err(|_| Error::Closed)?,
            ),
            None => (self.source.idle_scope()?, None),
        };
        let provider = &self.source.provider;
        restore::restore_with_owner(provider, binding, input, &mut self.port, &scope).map_err(
            |error| {
                if let Some(delivery) = delivery {
                    delivery.reject();
                }
                restore::record_rejection(&scope, error)
            },
        )
    }
}

pub(super) fn failure(error: HostError) -> Error {
    Error::Projection(WorkspaceProjectionError::Host(error))
}
