use super::WorkspaceEffectScope;
use super::{WorkspaceAppOwner, WorkspaceProjectionError};
use crate::search_navigation::{ScrollBinding, delivery::ProjectionDelivery};
use crate::{HostError, effects::HostEffectApplier, event_batch::EventBatch};
use katana_ui_core::egui::text_command_surface::KucOpaqueHostEffectBatch;

impl WorkspaceEffectScope {
    pub(crate) fn effect_with_delivery(
        &self,
        edit_revision: u64,
        batch: EventBatch,
        projection: &ProjectionDelivery,
    ) -> KucOpaqueHostEffectBatch {
        self.mark_activity();
        let scope = self.clone();
        let delivery = projection.capture(&batch.text);
        KucOpaqueHostEffectBatch::from_handler(move || {
            scope.consume(edit_revision, batch, Some(delivery))
        })
    }

    pub(crate) fn prepare_current(
        &self,
        owner: &WorkspaceAppOwner,
    ) -> Result<(), WorkspaceProjectionError> {
        if self.guard(owner).is_some() {
            return Err(WorkspaceProjectionError::Host(HostError::StaleProjection));
        }
        let host = owner
            .coordinator
            .active_host()
            .ok_or(WorkspaceProjectionError::Host(HostError::MissingProjection))?;
        let errors = host.effect_error_slot();
        let _notice = errors
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
        HostEffectApplier::prepare_projection(
            &host.shared(),
            self.projection,
            ScrollBinding::Workspace(self.stamp.clone()),
        )
        .map_err(WorkspaceProjectionError::Host)
    }
}
