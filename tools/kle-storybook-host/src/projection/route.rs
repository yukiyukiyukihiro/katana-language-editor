use super::{EventBatch, LeaseFactory};
use crate::search_navigation::delivery::ProjectionDelivery;
use crate::{
    host::{HostError, State},
    workspace_owner::projection::WorkspaceEffectScope,
};
use katana_ui_core::egui::text_command_surface::{
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError, KucRootEventBatchContext,
};
use std::{cell::RefCell, rc::Rc};

struct LeaseRouter {
    state: Rc<RefCell<State>>,
    error_slot: Rc<RefCell<Option<String>>>,
    expected: u64,
    projection: u64,
    scope: Option<WorkspaceEffectScope>,
    delivery: ProjectionDelivery,
}

impl LeaseRouter {
    fn dispatch(
        &self,
        context: KucRootEventBatchContext,
    ) -> Result<Option<KucOpaqueHostEffectBatch>, KucOpaqueHostEffectError> {
        if let Some(scope) = &self.scope {
            scope.observe_transport(&context);
        }
        let events = context.selection_dialog_events().to_vec();
        let batch = EventBatch::from_context(context);
        if !events.is_empty() {
            let scope = self.scope.as_ref().ok_or(KucOpaqueHostEffectError)?;
            return Ok(Some(scope.effect_with_dialog(
                self.expected,
                batch,
                events,
                Some(&self.delivery),
            )));
        }
        if batch.is_empty() {
            return Ok(None);
        }
        Ok(Some(self.batch_effect(batch)))
    }

    fn batch_effect(&self, batch: EventBatch) -> KucOpaqueHostEffectBatch {
        match &self.scope {
            Some(scope) => scope.effect_with_delivery(self.expected, batch, &self.delivery),
            None => LeaseFactory::batch_effect_with_delivery(
                Rc::clone(&self.state),
                Rc::clone(&self.error_slot),
                self.expected,
                self.projection,
                batch,
                Ok(self.delivery.clone()),
            ),
        }
    }
}

impl LeaseFactory<'_> {
    pub(super) fn router(
        state: Rc<RefCell<State>>,
        error_slot: Rc<RefCell<Option<String>>>,
        expected: u64,
        projection: u64,
        scope: Option<WorkspaceEffectScope>,
        delivery: ProjectionDelivery,
    ) -> impl FnMut(
        KucRootEventBatchContext,
    ) -> Result<Option<KucOpaqueHostEffectBatch>, KucOpaqueHostEffectError>
    + use<> {
        let router = LeaseRouter {
            state,
            error_slot,
            expected,
            projection,
            scope,
            delivery,
        };
        move |context| router.dispatch(context)
    }

    #[cfg(test)]
    pub(crate) fn batch_effect(
        state: Rc<RefCell<State>>,
        errors: Rc<RefCell<Option<String>>>,
        revision: u64,
        projection: u64,
        batch: EventBatch,
    ) -> KucOpaqueHostEffectBatch {
        let delivery = Self::projection_delivery(&state);
        Self::batch_effect_with_delivery(state, errors, revision, projection, batch, delivery)
    }

    fn batch_effect_with_delivery(
        state: Rc<RefCell<State>>,
        errors: Rc<RefCell<Option<String>>>,
        revision: u64,
        projection: u64,
        batch: EventBatch,
        delivery: Result<ProjectionDelivery, HostError>,
    ) -> KucOpaqueHostEffectBatch {
        KucOpaqueHostEffectBatch::from_handler(move || {
            let clear_error = state
                .try_borrow()
                .map(|current| batch.clears_error(&current));
            let result = delivery.and_then(|delivery| {
                Self::apply_delivery_batch(&state, revision, projection, batch, delivery)
            });
            match clear_error {
                Ok(clear_error) => Self::record_effect_result(&errors, result, clear_error),
                Err(_) => match result {
                    Ok(()) => Self::record_effect_result(
                        &errors,
                        Err(HostError::StateBorrowConflict),
                        false,
                    ),
                    Err(error) => Self::record_effect_result(&errors, Err(error), false),
                },
            }
        })
    }

    fn apply_delivery_batch(
        state: &Rc<RefCell<State>>,
        revision: u64,
        projection: u64,
        batch: EventBatch,
        delivery: ProjectionDelivery,
    ) -> Result<(), HostError> {
        let attempt = delivery.capture(&batch.text);
        let result =
            crate::effects::HostEffectApplier::apply_batch(state, revision, projection, batch);
        if result.is_err() {
            attempt.reject();
        }
        result
    }
}
