use super::super::staging::Queue;
use super::WorkspaceEffectScope;
use katana_ui_core::egui::text_command_surface::{
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError,
};
use std::rc::Weak;

impl WorkspaceEffectScope {
    pub(in crate::workspace_owner::projection) fn with_sealed_staging(
        mut self,
        queue: Option<Weak<Queue>>,
    ) -> Self {
        self.sealed_staging = queue;
        self
    }

    pub(crate) fn idle_effect(&self) -> Option<KucOpaqueHostEffectBatch> {
        let queue = self.sealed_staging.clone()?;
        Some(KucOpaqueHostEffectBatch::from_handler(move || {
            queue
                .upgrade()
                .ok_or(KucOpaqueHostEffectError)?
                .acknowledge_idle()
        }))
    }
}
