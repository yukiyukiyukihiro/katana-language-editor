use super::WorkspaceEffectScope;
use std::{cell::Cell, rc::Rc};

impl WorkspaceEffectScope {
    pub(in crate::workspace_owner::projection) fn with_notice_protection(
        mut self,
        protection: Rc<Cell<Option<u64>>>,
    ) -> Self {
        self.notice_protection = Some(protection);
        self
    }

    pub(super) fn notice_is_protected(&self) -> bool {
        self.notice_protection
            .as_ref()
            .is_some_and(|value| value.get() == Some(self.projection))
    }

    pub(super) fn protect_global_notice(&self) {
        if let Some(value) = &self.notice_protection {
            value.set(Some(self.projection));
        }
    }
}
