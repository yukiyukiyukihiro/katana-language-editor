use super::{DocumentSnapshot, EditTransaction, EditingError};

#[derive(Debug, Clone, Default)]
pub struct EditingHistory {
    undo: Vec<EditTransaction>,
    redo: Vec<EditTransaction>,
    expected_revision: Option<u64>,
}

impl EditingHistory {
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
            self.undo.push(transaction);
            self.redo.clear();
            self.expected_revision = Some(result.revision());
        }
        Ok(result)
    }

    pub fn undo(&mut self, snapshot: &DocumentSnapshot) -> Result<DocumentSnapshot, EditingError> {
        self.check_revision(snapshot)?;
        let transaction = self.undo.last().ok_or(EditingError::EmptyHistory)?.clone();
        let reverse = transaction.history_reverse_at(snapshot);
        let result = reverse.apply(snapshot)?;
        self.undo.pop();
        self.redo.push(transaction);
        self.expected_revision = Some(result.revision());
        Ok(result)
    }

    pub fn redo(&mut self, snapshot: &DocumentSnapshot) -> Result<DocumentSnapshot, EditingError> {
        self.check_revision(snapshot)?;
        let stored = self.redo.last().ok_or(EditingError::EmptyHistory)?.clone();
        let transaction = stored.history_redo_at(snapshot);
        let result = transaction.apply(snapshot)?;
        self.redo.pop();
        self.undo.push(stored);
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
        self.undo.len()
    }
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }
}

#[cfg(test)]
mod tests {
    use super::{DocumentSnapshot, EditTransaction, EditingHistory};
    use crate::editing::{ByteSelection, EditingError};

    #[test]
    fn cloning_history_shares_transaction_text_buffers() -> Result<(), EditingError> {
        let snapshot = DocumentSnapshot::new("a", ByteSelection::new(1, 1), 0, false)?;
        let mut history = EditingHistory::new();
        let transaction = EditTransaction::new(&snapshot, "b", ByteSelection::new(1, 1))?;
        history.apply(&snapshot, transaction)?;
        let cloned = history.clone();
        let stored = history.undo.first().ok_or(EditingError::EmptyHistory)?;
        let copied = cloned.undo.first().ok_or(EditingError::EmptyHistory)?;
        assert!(stored.shares_payload_with(copied));
        Ok(())
    }
}
