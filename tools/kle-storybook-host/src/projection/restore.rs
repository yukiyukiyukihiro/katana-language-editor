use super::LeaseFactory;
use crate::{
    host::{HostError, State},
    workspace_owner::projection::WorkspaceEffectScope,
};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
use std::rc::Rc;

impl LeaseFactory<'_> {
    pub(crate) fn issue_history_restore(
        &self,
        candidate: &State,
        revision: u64,
        scope: Option<WorkspaceEffectScope>,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        let preview = self.host.isolated_history_preview(candidate, revision)?;
        let factory = LeaseFactory::new(&preview);
        let display = preview.shared();
        let snapshot = candidate.snapshot().clone();
        let token = factory.token(&display, &snapshot, revision)?;
        let source = self.host.shared();
        let expected = snapshot.revision();
        let resolver =
            Self::context_menu_enabled_resolver(&source, scope.as_ref(), expected, revision);
        let router = Self::router(
            Rc::clone(&source),
            self.host.effect_error_slot(),
            expected,
            revision,
            scope,
            candidate.search_navigation.delivery_view(),
        );
        Ok(
            EguiTextCommandSurfaceHostProjectionLease::new(token, router)
                .with_status_diagnostics(factory.status_lease())
                .with_context_menu_enabled_resolver(resolver),
        )
    }
}
