use crate::host::State;
use katana_ui_core::egui::text_command_surface::KucContextMenuEnabledResolverError;
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

const INGEST_CLIPBOARD: &str = "ingest_clipboard";

impl State {
    pub(crate) fn context_image_available(
        &mut self,
        expected_revision: u64,
        expected_projection_revision: u64,
    ) -> Result<bool, KucContextMenuEnabledResolverError> {
        if self.snapshot.revision() != expected_revision
            || self.latest_projection_revision != expected_projection_revision
        {
            return Err(KucContextMenuEnabledResolverError);
        }
        Ok(self.clipboard.has_image_payload())
    }
}

impl super::LeaseFactory<'_> {
    pub(super) fn context_menu_enabled_resolver(
        state: &Rc<RefCell<State>>,
        scope: Option<&crate::workspace_owner::projection::WorkspaceEffectScope>,
        expected_revision: u64,
        expected_projection_revision: u64,
    ) -> impl FnMut(&str, bool) -> Result<bool, KucContextMenuEnabledResolverError> + 'static + use<>
    {
        let mut scoped = scope.map(|scope| {
            scope.context_menu_enabled_resolver(expected_revision, expected_projection_revision)
        });
        let state = Rc::downgrade(state);
        move |item_id, static_enabled| match scoped.as_mut() {
            Some(resolver) => resolver(item_id, static_enabled),
            None => standalone_resolver(
                &state,
                item_id,
                static_enabled,
                expected_revision,
                expected_projection_revision,
            ),
        }
    }
}

fn standalone_resolver(
    state: &Weak<RefCell<State>>,
    item_id: &str,
    static_enabled: bool,
    expected_revision: u64,
    expected_projection_revision: u64,
) -> Result<bool, KucContextMenuEnabledResolverError> {
    if item_id != INGEST_CLIPBOARD {
        return Ok(static_enabled);
    }
    let state = state.upgrade().ok_or(KucContextMenuEnabledResolverError)?;
    let mut state = state
        .try_borrow_mut()
        .map_err(|_| KucContextMenuEnabledResolverError)?;
    state.context_image_available(expected_revision, expected_projection_revision)
}

#[cfg(test)]
#[path = "context_capabilities_tests.rs"]
mod tests;
