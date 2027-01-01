use super::{EventBatch, LeaseFactory};
use crate::history_input::standalone::Queue;
use crate::search_navigation::delivery::ProjectionDelivery;
use crate::{
    host::{FunctionalEditorHost, HostError, State},
    workspace_owner::projection::WorkspaceEffectScope,
};
use katana_ui_core::egui::text_command_surface::{
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError, KucRootEventBatchContext,
};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

pub(super) enum Route {
    Direct,
    StandaloneStage(Weak<Queue>),
    Workspace(WorkspaceEffectScope),
}

impl From<Option<WorkspaceEffectScope>> for Route {
    fn from(scope: Option<WorkspaceEffectScope>) -> Self {
        scope.map_or(Self::Direct, Self::Workspace)
    }
}

impl Route {
    pub(super) fn workspace(&self) -> Option<&WorkspaceEffectScope> {
        match self {
            Self::Workspace(scope) => Some(scope),
            _ => None,
        }
    }
}

struct LeaseRouter {
    state: Rc<RefCell<State>>,
    error_slot: Rc<RefCell<Option<String>>>,
    expected: u64,
    projection: u64,
    route: Route,
    delivery: ProjectionDelivery,
}

impl LeaseRouter {
    fn dispatch(
        &self,
        context: KucRootEventBatchContext,
    ) -> Result<Option<KucOpaqueHostEffectBatch>, KucOpaqueHostEffectError> {
        if let Some(scope) = self.route.workspace() {
            scope.observe_transport(&context);
        }
        let events = context.selection_dialog_events().to_vec();
        let batch = EventBatch::from_context(context);
        if !events.is_empty() {
            let scope = self.route.workspace().ok_or(KucOpaqueHostEffectError)?;
            return Ok(Some(scope.effect_with_dialog(
                self.expected,
                batch,
                events,
                Some(&self.delivery),
            )));
        }
        if batch.is_empty() {
            return Ok(match &self.route {
                Route::Direct => None,
                Route::StandaloneStage(_) => Some(self.batch_effect(batch)),
                Route::Workspace(scope) => scope.idle_effect(),
            });
        }
        Ok(Some(self.batch_effect(batch)))
    }

    fn batch_effect(&self, batch: EventBatch) -> KucOpaqueHostEffectBatch {
        match &self.route {
            Route::Workspace(scope) => {
                scope.effect_with_delivery(self.expected, batch, &self.delivery)
            }
            Route::StandaloneStage(queue) => {
                Queue::effect(queue.clone(), batch, self.delivery.clone())
            }
            Route::Direct => LeaseFactory::batch_effect_with_delivery(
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
        host: &FunctionalEditorHost,
        expected: u64,
        projection: u64,
        route: Route,
        delivery: ProjectionDelivery,
    ) -> impl FnMut(
        KucRootEventBatchContext,
    ) -> Result<Option<KucOpaqueHostEffectBatch>, KucOpaqueHostEffectError>
    + use<> {
        let router = LeaseRouter {
            state: host.shared(),
            error_slot: host.effect_error_slot(),
            expected,
            projection,
            route,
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
        let result = crate::effects::HostEffectApplier::apply_ui_root_batch(
            state, revision, projection, batch,
        );
        if result.is_err() {
            attempt.reject();
        }
        result
    }
}
