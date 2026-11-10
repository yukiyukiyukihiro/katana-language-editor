use super::WorkspaceAppOwner;

impl WorkspaceAppOwner {
    pub fn request_inline_rename_group(&mut self, group_id: String) {
        self.projection.invalidate_retained_tabs();
        self.pending_inline_rename_group = Some(group_id);
        self.inline_rename_request_generation = uuid::Uuid::new_v4();
    }

    /// 未配送の開始要求を返す。保持だけではKUCでの表示成功を表さない。
    pub fn pending_inline_rename_group(&self) -> Option<&str> {
        self.pending_inline_rename_group.as_deref()
    }

    /// 一致する要求だけを解除し、文書・保存・bindingは変更しない。
    pub fn clear_pending_inline_rename_group(&mut self, expected_group_id: &str) -> bool {
        if self.pending_inline_rename_group.as_deref() != Some(expected_group_id) {
            return false;
        }
        self.pending_inline_rename_group = None;
        self.inline_rename_request_generation = uuid::Uuid::new_v4();
        true
    }
}
