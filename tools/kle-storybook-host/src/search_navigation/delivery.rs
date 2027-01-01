use super::{Issuance, SearchNavigationState};
use katana_ui_core::text_surface::{TextSurfaceEvent, TextSurfaceScrollRequestToken};
use std::{cell::Cell, rc::Rc};

mod journal_fork;
pub(crate) use journal_fork::{JournalFork, PreparedJournalCommit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Receipt {
    pub(super) token: TextSurfaceScrollRequestToken,
    pub(super) issued: Issuance,
}

#[derive(Clone, Default)]
pub(super) struct Journal {
    pending: Rc<Cell<Vec<Rc<Receipt>>>>,
}

#[derive(Clone)]
pub(crate) struct ProjectionDelivery {
    journal: Journal,
    receipt: Option<Receipt>,
}

pub(crate) struct DeliveryAttempt {
    journal: Journal,
    receipt: Option<Receipt>,
}

impl std::fmt::Debug for Journal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DeliveryJournal(..)")
    }
}

impl ProjectionDelivery {
    pub(crate) fn capture(&self, events: &[TextSurfaceEvent]) -> DeliveryAttempt {
        let receipt = self
            .receipt
            .as_ref()
            .filter(|receipt| {
                events.iter().any(|event| match event {
                    TextSurfaceEvent::ScrollRequestAcknowledged(value) => {
                        value.token == receipt.token
                    }
                    TextSurfaceEvent::ScrollRequestRejected { token, .. } => {
                        *token == receipt.token
                    }
                    _ => false,
                })
            })
            .cloned();
        DeliveryAttempt {
            journal: self.journal.clone(),
            receipt,
        }
    }
}

impl DeliveryAttempt {
    pub(crate) fn reject(self) {
        if let Some(receipt) = self.receipt {
            let mut entries = self.journal.pending.take();
            entries.push(Rc::new(receipt));
            self.journal.pending.set(entries);
        }
    }
}

impl Journal {
    pub(super) fn snapshot(&self) -> Vec<Rc<Receipt>> {
        let entries = self.pending.take();
        let snapshot = entries.clone();
        self.pending.set(entries);
        snapshot
    }

    pub(super) fn complete(&self, records: Vec<Rc<Receipt>>) {
        let mut entries = self.pending.take();
        entries.retain(|entry| !records.iter().any(|record| Rc::ptr_eq(entry, record)));
        self.pending.set(entries);
    }
}

impl SearchNavigationState {
    pub(crate) fn fork_journal(&mut self) -> JournalFork {
        let (local, fork) = self.journal.fork();
        self.journal = local;
        fork
    }

    pub(crate) fn prepare_journal_commit(
        &mut self,
        fork: JournalFork,
    ) -> Result<PreparedJournalCommit, JournalFork> {
        fork.prepare(self)
    }

    pub(crate) fn delivery_view(&self) -> ProjectionDelivery {
        ProjectionDelivery {
            journal: self.journal.clone(),
            receipt: self.receipt(),
        }
    }

    pub(super) fn receipt(&self) -> Option<Receipt> {
        Some(Receipt {
            token: self.pending.as_ref()?.token.clone(),
            issued: self.issued.clone()?,
        })
    }
}
