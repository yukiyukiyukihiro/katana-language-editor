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
        if !can_register_search(provider)? {
            return Ok((lease, Self(None)));
        }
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
        provider: &WorkspaceLeaseProvider,
        events: &[KucGlobalActionEvent],
    ) -> Result<Option<KucOpaqueHostEffectBatch>, CompleteRuntimeError> {
        match events {
            [] => Ok(None),
            [event] if event.target() == Self::target() => {
                let effect = self
                    .0
                    .take()
                    .ok_or(CompleteRuntimeError::GlobalActionMismatch)?;
                if close_confirmation_pending(provider).map_err(CompleteRuntimeError::Projection)? {
                    drop(effect);
                    return Ok(None);
                }
                Ok(Some(effect))
            }
            _ => Err(CompleteRuntimeError::GlobalActionMismatch),
        }
    }

    fn target() -> KucGlobalActionTarget {
        KucGlobalActionTarget::from_opaque_bytes(b"workspace-toggle-document-search")
    }
}

fn can_register_search(
    provider: &WorkspaceLeaseProvider,
) -> Result<bool, WorkspaceProjectionError> {
    let owner = provider
        .owner
        .try_borrow()
        .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
    /* WHY: 未読込の選択自体は有効。直接操作のエラー契約とは別に、入力経路だけを閉じる。 */
    let record = owner.coordinator.registry_for_owner().owner_active_record();
    Ok(owner.pending_close_request().is_none() && !matches!(record, Some((_, None))))
}

fn close_confirmation_pending(
    provider: &WorkspaceLeaseProvider,
) -> Result<bool, WorkspaceProjectionError> {
    let owner = provider
        .owner
        .try_borrow()
        .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
    /* WHY: 原本のModal判定は現在のタブ位置ではなく未解決の要求を見る。 */
    Ok(owner.pending_close_request().is_some())
}
