use super::WorkspaceEffectScope;
use crate::host::State;
use katana_ui_core::egui::text_command_surface::KucContextMenuEnabledResolverError;
use std::cell::RefCell;
use std::rc::Rc;

const INGEST_CLIPBOARD: &str = "ingest_clipboard";

impl WorkspaceEffectScope {
    pub(crate) fn context_menu_enabled_resolver(
        &self,
        expected_revision: u64,
        expected_projection_revision: u64,
    ) -> impl FnMut(&str, bool) -> Result<bool, KucContextMenuEnabledResolverError> + 'static + use<>
    {
        let scope = self.clone();
        move |item_id, static_enabled| {
            resolve_context_menu_enabled(
                &scope,
                item_id,
                static_enabled,
                expected_revision,
                expected_projection_revision,
            )
        }
    }
}

fn resolve_context_menu_enabled(
    scope: &WorkspaceEffectScope,
    item_id: &str,
    static_enabled: bool,
    expected_revision: u64,
    expected_projection_revision: u64,
) -> Result<bool, KucContextMenuEnabledResolverError> {
    if item_id != INGEST_CLIPBOARD {
        return Ok(static_enabled);
    }
    let Some(owner) = scope.owner.upgrade() else {
        return Err(KucContextMenuEnabledResolverError);
    };
    let owner = owner
        .try_borrow()
        .map_err(|_| KucContextMenuEnabledResolverError)?;
    if scope.guard(&owner).is_some() {
        return Err(KucContextMenuEnabledResolverError);
    }
    let host = owner
        .coordinator
        .active_host()
        .ok_or(KucContextMenuEnabledResolverError)?;
    clipboard_enabled(host, expected_revision, expected_projection_revision)
}

fn clipboard_enabled(
    host: &crate::FunctionalEditorHost,
    expected_revision: u64,
    expected_projection_revision: u64,
) -> Result<bool, KucContextMenuEnabledResolverError> {
    let shared: Rc<RefCell<State>> = host.shared();
    let mut state = shared
        .try_borrow_mut()
        .map_err(|_| KucContextMenuEnabledResolverError)?;
    state.context_image_available(expected_revision, expected_projection_revision)
}

#[cfg(test)]
#[path = "context_capabilities_tests.rs"]
mod tests;
