use crate::host::{FunctionalEditorHost, HostError};
use katana_language_editor::editing::{ByteSelection, DocumentSnapshot, EditingError};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct HistorySelectionPoint {
    document: Uuid,
    snapshot: DocumentSnapshot,
}

impl PartialEq for HistorySelectionPoint {
    fn eq(&self, other: &Self) -> bool {
        self.document == other.document
            && self.snapshot.text() == other.snapshot.text()
            && self.snapshot.selection() == other.snapshot.selection()
    }
}

impl Eq for HistorySelectionPoint {}

impl HistorySelectionPoint {
    pub fn selection(&self) -> ByteSelection {
        self.snapshot.selection()
    }

    pub fn text(&self) -> &str {
        self.snapshot.text()
    }

    fn validate_current(
        &self,
        current: &DocumentSnapshot,
        document: Uuid,
        expected: u64,
    ) -> Result<(), HostError> {
        if self.document != document {
            return Err(HostError::HistoryDocumentChanged);
        }
        let actual = current.revision();
        if actual != expected {
            return Err(HostError::StaleRevision { expected, actual });
        }
        if current.text() != self.snapshot.text() {
            return Err(HostError::HistoryBodyChanged);
        }
        if current.is_read_only() {
            return Err(EditingError::ReadOnly.into());
        }
        Ok(())
    }
}

impl FunctionalEditorHost {
    pub fn capture_history_selection(&self) -> Result<HistorySelectionPoint, HostError> {
        let shared = self.shared();
        let state = shared
            .try_borrow()
            .map_err(|_| HostError::StateBorrowConflict)?;
        Ok(HistorySelectionPoint {
            document: self.document_identity,
            snapshot: state.snapshot.clone(),
        })
    }

    pub fn restore_history_selection(
        &self,
        point: &HistorySelectionPoint,
        expected_revision: u64,
    ) -> Result<(), HostError> {
        let shared = self.shared();
        let mut state = shared
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        point.validate_current(&state.snapshot, self.document_identity, expected_revision)?;
        state.move_selection(point.selection())
    }
}

#[cfg(test)]
mod tests;
