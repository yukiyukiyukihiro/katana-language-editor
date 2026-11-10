use super::pending_tab_action::PendingTabAction;
use super::{WorkspaceAppOwner, WorkspaceOwnerFault, operations::WorkspaceOperation};
use crate::{DocumentAdmissionError, GroupLifecycleAction, WorkspaceSaveReport};

pub type GroupPopupApplyResult = Result<
    Option<WorkspaceOperation<Result<WorkspaceSaveReport, DocumentAdmissionError>>>,
    GroupPopupApplyError,
>;

#[derive(Debug, thiserror::Error)]
pub enum GroupPopupApplyError {
    #[error("queued group operation no longer belongs to the current projection")]
    ProjectionChanged,
    #[error("queued group owner failure: {0}")]
    Owner(#[from] WorkspaceOwnerFault),
    #[error("queued group catalog failure: {0}")]
    Catalog(#[from] crate::HostError),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
/// 原本のgroup UI由来の意味操作を一つ選ぶ。UI frameの生成・認証は行わない。
pub struct GroupPopupActionSelection {
    selected: Option<(PopupPriority, GroupLifecycleAction)>,
    authorization: Option<uuid::Uuid>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PopupPriority {
    Header,
    Rename,
    Recolor,
    Ungroup,
    Close,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("group action is not supported by popup selection")]
pub struct GroupPopupActionSelectionError(pub GroupLifecycleAction);

impl GroupPopupActionSelection {
    pub(super) fn select_header_collapse(&mut self, id: String) {
        self.authorization = None;
        self.selected = Some((
            PopupPriority::Header,
            GroupLifecycleAction::ToggleCollapse { id },
        ));
    }

    pub fn select(
        &mut self,
        action: GroupLifecycleAction,
    ) -> Result<(), GroupPopupActionSelectionError> {
        let rank = match action {
            GroupLifecycleAction::Rename { .. } => PopupPriority::Rename,
            GroupLifecycleAction::Recolor { .. } => PopupPriority::Recolor,
            GroupLifecycleAction::Ungroup { .. } => PopupPriority::Ungroup,
            GroupLifecycleAction::Close { .. } => PopupPriority::Close,
            unsupported => return Err(GroupPopupActionSelectionError(unsupported)),
        };
        if self
            .selected
            .as_ref()
            .is_none_or(|(current, _)| rank >= *current)
        {
            self.authorization = None;
            self.selected = Some((rank, action));
        }
        Ok(())
    }

    pub(super) fn into_selected(self) -> Option<GroupLifecycleAction> {
        self.selected.map(|(_, action)| action)
    }

    pub(super) fn selected(&self) -> Option<&GroupLifecycleAction> {
        self.selected.as_ref().map(|(_, action)| action)
    }
}

impl WorkspaceAppOwner {
    /// headerの意味操作を同じ単一枠へ置き、次のUI更新まで適用しない。
    pub fn queue_group_collapse(&mut self, id: String) {
        let mut selection = GroupPopupActionSelection::default();
        selection.select_header_collapse(id);
        self.pending_tab_action
            .set(PendingTabAction::Group(selection));
    }

    /// 描画側からの正規化済み候補を待機させ、文書や保存にはまだ適用しない。
    pub fn queue_group_popup_action(
        &mut self,
        action: GroupLifecycleAction,
    ) -> Result<(), GroupPopupActionSelectionError> {
        if let PendingTabAction::Group(selection) = &mut self.pending_tab_action.action {
            let result = selection.select(action.clone());
            if result.is_ok() && selection.selected() == Some(&action) {
                self.pending_tab_action.phase = None;
            }
            return result;
        }
        let mut selection = GroupPopupActionSelection::default();
        selection.select(action)?;
        self.pending_tab_action
            .set(PendingTabAction::Group(selection));
        Ok(())
    }

    pub fn pending_group_popup_action(&self) -> Option<&GroupLifecycleAction> {
        match &self.pending_tab_action.action {
            PendingTabAction::Group(selection) => selection.selected(),
            _ => None,
        }
    }

    pub(in crate::workspace_owner) fn authorize_pending_group_action(
        &mut self,
        action: &GroupLifecycleAction,
        authorization: uuid::Uuid,
    ) {
        if let PendingTabAction::Group(selection) = &mut self.pending_tab_action.action
            && selection.selected() == Some(action)
        {
            selection.authorization = Some(authorization);
        }
    }

    /// 待機値を先に消費する。保存失敗やowner faultでも暗黙に再実行しない。
    pub fn apply_pending_group_popup_action(&mut self) -> GroupPopupApplyResult {
        let slot = std::mem::take(&mut self.pending_tab_action);
        if let PendingTabAction::Group(selection) = slot.action {
            return self.apply_selected_group_popup_action(selection);
        }
        self.pending_tab_action = slot;
        Ok(None)
    }

    /// 選択済み操作だけを既存owner経路へ一回渡し、未選択ならownerへ触れない。
    pub fn apply_selected_group_popup_action(
        &mut self,
        selection: GroupPopupActionSelection,
    ) -> GroupPopupApplyResult {
        let authorization = selection.authorization;
        let Some(action) = selection.into_selected() else {
            return Ok(None);
        };
        self.apply_queued_group_lifecycle(action, authorization)
            .map(Some)
    }
}
