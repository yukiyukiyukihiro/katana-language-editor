use super::LeaseFactory;
use crate::{
    event_batch::EventBatch,
    host::{HostError, State},
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, KucContextMenuEnabledResolverError,
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError, KucRootEventBatchContext,
};

impl LeaseFactory<'_> {
    pub(crate) fn issue_history_preview(
        &self,
        candidate: &State,
        reserved_projection: u64,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        self.verify_reserved_source_projection(reserved_projection)?;
        let preview = self
            .host
            .isolated_history_preview(candidate, reserved_projection)?;
        Self::assemble_history_preview_lease(preview, reserved_projection)
    }

    fn verify_reserved_source_projection(&self, reserved_projection: u64) -> Result<(), HostError> {
        let source = self.host.shared();
        if source
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?
            .latest_projection_revision
            != reserved_projection
        {
            return Err(HostError::StaleProjection);
        }
        Ok(())
    }

    pub(crate) fn assemble_history_preview_lease(
        preview: crate::FunctionalEditorHost,
        reserved_projection: u64,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        let factory = LeaseFactory::new(&preview);
        let state = preview.shared();
        let snapshot = state
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?
            .snapshot()
            .clone();
        let token = factory.token(&state, &snapshot, reserved_projection)?;
        let router = Self::preview_router;
        Ok(
            EguiTextCommandSurfaceHostProjectionLease::new(token, router)
                .with_status_diagnostics(factory.status_lease())
                .with_context_menu_enabled_resolver(Self::preview_context_menu_resolver),
        )
    }

    fn preview_router(
        context: KucRootEventBatchContext,
    ) -> Result<Option<KucOpaqueHostEffectBatch>, KucOpaqueHostEffectError> {
        let has_dialog_events = !context.selection_dialog_events().is_empty();
        let batch = EventBatch::from_context(context);
        Self::preview_effect(has_dialog_events, batch)
    }

    fn preview_effect(
        has_dialog_events: bool,
        batch: EventBatch,
    ) -> Result<Option<KucOpaqueHostEffectBatch>, KucOpaqueHostEffectError> {
        if has_dialog_events {
            return Err(KucOpaqueHostEffectError);
        }
        if batch.is_empty() {
            return Ok(None);
        }
        Ok(Some(KucOpaqueHostEffectBatch::from_handler(|| {
            Err(KucOpaqueHostEffectError)
        })))
    }

    fn preview_context_menu_resolver(
        _item_id: &str,
        _static_enabled: bool,
    ) -> Result<bool, KucContextMenuEnabledResolverError> {
        Err(KucContextMenuEnabledResolverError)
    }
}

#[cfg(test)]
#[path = "preview_tests.rs"]
mod tests;
