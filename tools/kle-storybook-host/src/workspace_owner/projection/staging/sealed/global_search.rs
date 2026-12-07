use crate::{
    CompleteRuntimeError, WorkspaceGlobalOperation, WorkspaceLeaseProvider,
    WorkspaceProjectionError,
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease as Lease, KucGlobalAction, KucGlobalActionEvent,
    KucGlobalActionTarget, KucGlobalActionsProjection, KucGlobalShortcut, KucOpaqueHostEffectBatch,
};

pub(super) struct GlobalSearch(Option<KucOpaqueHostEffectBatch>);

impl GlobalSearch {
    pub(super) fn prepare(
        provider: &WorkspaceLeaseProvider,
        lease: Lease,
        shortcut: Option<KucGlobalShortcut>,
    ) -> Result<(Lease, Self), WorkspaceProjectionError> {
        let Some(shortcut) = shortcut else {
            return Ok((lease, Self(None)));
        };
        let effect =
            provider.prepare_global_operation(WorkspaceGlobalOperation::ToggleDocSearch)?;
        if effect.is_none() {
            return Ok((lease, Self(None)));
        }
        let action = KucGlobalAction::new(Self::target(), "Toggle document search", shortcut);
        let projection = KucGlobalActionsProjection::shortcut_only().action(action);
        Ok((lease.with_global_actions(projection), Self(effect)))
    }

    pub(super) fn claim(
        &mut self,
        events: &[KucGlobalActionEvent],
    ) -> Result<Option<KucOpaqueHostEffectBatch>, CompleteRuntimeError> {
        match events {
            [] => Ok(None),
            [event] if event.target() == Self::target() => self
                .0
                .take()
                .map(Some)
                .ok_or(CompleteRuntimeError::GlobalActionMismatch),
            _ => Err(CompleteRuntimeError::GlobalActionMismatch),
        }
    }

    fn target() -> KucGlobalActionTarget {
        KucGlobalActionTarget::from_opaque_bytes(b"workspace-toggle-document-search")
    }
}
