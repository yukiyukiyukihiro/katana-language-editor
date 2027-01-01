use katana_language_editor::editing::{
    DocumentSnapshot, EditTransaction, EditingError, EditingTimeline,
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct DirectPoint {
    before: DocumentSnapshot,
    after: DocumentSnapshot,
}

#[derive(Debug, Clone, Default)]
pub struct HostHistory {
    timeline: EditingTimeline<DirectPoint>,
    current: Option<DirectPoint>,
    expected_revision: Option<u64>,
}

impl HostHistory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(
        &mut self,
        snapshot: &DocumentSnapshot,
        transaction: EditTransaction,
    ) -> Result<DocumentSnapshot, EditingError> {
        self.check_revision(snapshot)?;
        let result = transaction.apply(snapshot)?;
        if result.revision() != snapshot.revision() {
            self.record_transaction(snapshot, &result);
        }
        Ok(result)
    }

    fn record_transaction(&mut self, before: &DocumentSnapshot, after: &DocumentSnapshot) {
        if self.current.is_none() {
            self.timeline.checkpoint(&DirectPoint {
                before: before.clone(),
                after: before.clone(),
            });
        }
        let point = DirectPoint {
            before: before.clone(),
            after: after.clone(),
        };
        self.timeline.clear_redo();
        self.timeline.checkpoint(&point);
        self.current = Some(point);
        self.expected_revision = Some(after.revision());
    }

    pub fn undo(&mut self, snapshot: &DocumentSnapshot) -> Result<DocumentSnapshot, EditingError> {
        self.check_revision(snapshot)?;
        let current = self.current.as_ref().ok_or(EditingError::EmptyHistory)?;
        let mut candidate = self.timeline.clone();
        let target = candidate.undo(current).ok_or(EditingError::EmptyHistory)?;
        if snapshot.is_read_only() {
            return Err(EditingError::ReadOnly);
        }
        if snapshot.text() != current.after.text() {
            return Err(EditingError::PreimageMismatch);
        }
        let result =
            EditTransaction::new(snapshot, current.before.text(), current.before.selection())?
                .apply(snapshot)?;
        self.timeline = candidate;
        self.current = Some(target);
        self.expected_revision = Some(result.revision());
        Ok(result)
    }

    pub fn redo(&mut self, snapshot: &DocumentSnapshot) -> Result<DocumentSnapshot, EditingError> {
        self.check_revision(snapshot)?;
        let current = self.current.as_ref().ok_or(EditingError::EmptyHistory)?;
        let mut candidate = self.timeline.clone();
        let target = candidate.redo(current).ok_or(EditingError::EmptyHistory)?;
        if snapshot.is_read_only() {
            return Err(EditingError::ReadOnly);
        }
        if snapshot.text() != target.before.text() {
            return Err(EditingError::PreimageMismatch);
        }
        let result = EditTransaction::new(snapshot, target.after.text(), target.after.selection())?
            .apply(snapshot)?;
        self.timeline = candidate;
        self.current = Some(target);
        self.expected_revision = Some(result.revision());
        Ok(result)
    }

    fn check_revision(&self, snapshot: &DocumentSnapshot) -> Result<(), EditingError> {
        match self.expected_revision {
            Some(expected) if snapshot.revision() != expected => Err(EditingError::StaleRevision {
                expected,
                actual: snapshot.revision(),
            }),
            _ => Ok(()),
        }
    }

    pub fn undo_len(&self) -> usize {
        self.current
            .as_ref()
            .map_or(0, |current| self.timeline.undo_len(current))
    }

    pub fn redo_len(&self) -> usize {
        self.current
            .as_ref()
            .map_or(0, |current| self.timeline.redo_len(current))
    }
}

mod observed;
mod owner;
pub use observed::{
    HistoryBinding, HistoryMovePlan, HistoryTransitionError, MigrationFailure,
    ObservedDocumentHistory,
};
pub(crate) use owner::HistoryOwner;
pub type DirectDocumentHistory = HostHistory;

#[cfg(test)]
mod tests;
