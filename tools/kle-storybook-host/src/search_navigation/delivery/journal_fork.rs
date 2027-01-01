use super::{Journal, Receipt, SearchNavigationState};
use std::{cell::Cell, rc::Rc};

pub(crate) struct JournalFork {
    original: Journal,
    local: Journal,
    base: Vec<Rc<Receipt>>,
}

pub(crate) struct PreparedJournalCommit {
    original: Journal,
    local: Journal,
    base: Vec<Rc<Receipt>>,
}

impl Journal {
    pub(super) fn fork(&self) -> (Journal, JournalFork) {
        let base = self.snapshot();
        let local = Journal {
            pending: Rc::new(Cell::new(base.clone())),
        };
        let fork = JournalFork {
            original: self.clone(),
            local: local.clone(),
            base,
        };
        (local, fork)
    }
}

impl JournalFork {
    pub(super) fn prepare(
        self,
        candidate: &mut SearchNavigationState,
    ) -> Result<PreparedJournalCommit, Self> {
        if !Rc::ptr_eq(&self.local.pending, &candidate.journal.pending) {
            return Err(self);
        }
        candidate.journal = self.original.clone();
        Ok(PreparedJournalCommit {
            original: self.original,
            local: self.local,
            base: self.base,
        })
    }
}

impl PreparedJournalCommit {
    pub(crate) fn commit(self) {
        let local = self.local.snapshot();
        let mut original = self.original.pending.take();
        original.retain(|entry| !contains(&self.base, entry) || contains(&local, entry));
        original.extend(
            local
                .into_iter()
                .filter(|entry| !contains(&self.base, entry)),
        );
        self.original.pending.set(original);
    }
}

fn contains(entries: &[Rc<Receipt>], target: &Rc<Receipt>) -> bool {
    entries.iter().any(|entry| Rc::ptr_eq(entry, target))
}

#[cfg(test)]
#[path = "journal_fork_tests.rs"]
mod tests;
