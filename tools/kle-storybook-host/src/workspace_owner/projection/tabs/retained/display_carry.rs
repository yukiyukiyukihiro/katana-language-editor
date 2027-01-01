use super::{RetainedTabSession, TabCatalog};
use crate::WorkspaceBindingStamp;
use uuid::Uuid;

impl RetainedTabSession {
    pub(in crate::workspace_owner) fn reject_queued_authority(&self, token: Uuid) {
        if self.has_identity(token) && self.active.get() {
            self.invalidate();
        }
    }

    pub(in crate::workspace_owner) fn eligible_display_carry(&self) -> bool {
        self.active.get() || self.display_carry.get()
    }

    pub(in crate::workspace_owner) fn permit_display_carry(&self) {
        if !self.active.get() {
            self.display_carry.set(true);
        }
    }

    pub(super) fn take_display_carry(
        &self,
        root: Uuid,
        stamp: &WorkspaceBindingStamp,
        catalog: &TabCatalog,
    ) -> Option<Uuid> {
        if !self.display_carry.replace(false)
            || self.active.get()
            || self.root != root
            || !self.stamp.same_navigation_binding(stamp)
        {
            return None;
        }
        let expected = self.expected.take();
        let matches = expected
            .as_ref()
            .is_some_and(|key| key.same_except_group_attributes(&catalog.semantic_key()));
        self.expected.set(expected);
        matches.then_some(self.display_identity)
    }
}
