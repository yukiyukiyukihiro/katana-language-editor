/* WHY: 表示tokenの構築と、配送lease・standalone拒否結果の所有を分離する。 */
use super::{LeaseFactory, Route};
use crate::{
    host::{HostError, State},
    status::StatusProjection,
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfacePresentationToken,
    KucOpaqueHostEffectError, StatusDiagnosticsProjectionLease,
};
use std::{cell::RefCell, rc::Rc};

#[path = "restore.rs"]
mod restore;

impl<'a> LeaseFactory<'a> {
    pub(crate) fn history_text(
        &self,
        candidate: &State,
    ) -> Result<katana_ui_core::text_surface::TextSurfacePresentation, HostError> {
        let preview = self
            .host
            .isolated_history_preview(candidate, candidate.latest_projection_revision)?;
        let decorations = crate::search_decorations::SearchDecorations::for_state(candidate)?;
        self.text(
            &preview.shared(),
            candidate.snapshot(),
            decorations.annotations,
        )
    }

    pub(super) fn lease(
        &self,
        state: Rc<RefCell<State>>,
        token: EguiTextCommandSurfacePresentationToken,
        expected_revision: u64,
        expected_projection_revision: u64,
        route: Route,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HostError> {
        let delivery = Self::projection_delivery(&state)?;
        let context_resolver = Self::context_menu_enabled_resolver(
            &state,
            route.workspace(),
            expected_revision,
            expected_projection_revision,
        );
        let router = Self::router(
            self.host,
            expected_revision,
            expected_projection_revision,
            route,
            delivery,
        );
        let lease = EguiTextCommandSurfaceHostProjectionLease::new(token, router);
        Ok(lease
            .with_status_diagnostics(self.status_lease())
            .with_context_menu_enabled_resolver(context_resolver))
    }

    pub(super) fn status_lease(&self) -> StatusDiagnosticsProjectionLease {
        StatusDiagnosticsProjectionLease::new().with_status_bar(StatusProjection::for_document(
            self.host.state().dirty,
            self.host.last_effect_error().as_deref(),
        ))
    }

    pub(super) fn record_effect_result(
        error_slot: &RefCell<Option<String>>,
        result: Result<(), HostError>,
        clear_error: bool,
    ) -> Result<(), KucOpaqueHostEffectError> {
        match result {
            Ok(()) => {
                if clear_error {
                    *error_slot.borrow_mut() = None;
                }
                Ok(())
            }
            Err(error) => {
                let handled_rejection = error.is_handled_rejection();
                *error_slot.borrow_mut() = Some(error.to_string());
                if handled_rejection {
                    Ok(())
                } else {
                    Err(KucOpaqueHostEffectError)
                }
            }
        }
    }
}
