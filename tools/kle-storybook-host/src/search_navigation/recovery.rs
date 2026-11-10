use super::delivery::Receipt;
use super::{Issuance, ScrollBinding, SearchNavigationState};

impl SearchNavigationState {
    #[cfg(test)]
    pub(crate) fn assert_no_pending_terminal(&self) {
        assert!(self.pending.is_none());
        assert!(self.terminal.is_none());
    }

    pub(crate) fn current_binding(&self) -> ScrollBinding {
        self.binding.clone()
    }

    pub(crate) fn plan_recovery(&mut self, binding: ScrollBinding) -> Vec<std::rc::Rc<Receipt>> {
        let records = self.journal.snapshot();
        if records
            .iter()
            .any(|receipt| self.receipt().as_ref() == Some(receipt.as_ref()))
        {
            self.abandon();
        }
        if self.binding != binding {
            if self
                .issued
                .as_ref()
                .is_some_and(|issued| issued.binding != binding)
            {
                self.abandon();
            }
            self.binding = binding;
        }
        records
    }

    pub(crate) fn commit_recovery(&self, records: Vec<std::rc::Rc<Receipt>>) {
        self.journal.complete(records);
    }

    pub(super) fn issuance(&self, edit_revision: u64, projection_revision: u64) -> Issuance {
        Issuance {
            edit_revision,
            projection_revision,
            binding: self.binding.clone(),
        }
    }

    fn abandon(&mut self) {
        self.terminal = None;
        self.clear_pending();
    }
}
