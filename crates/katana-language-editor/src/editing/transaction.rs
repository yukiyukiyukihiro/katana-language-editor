use super::{ByteSelection, DocumentSnapshot, EditingError};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditTransaction {
    before_text: Arc<str>,
    before_selection: ByteSelection,
    after_text: Arc<str>,
    after_selection: ByteSelection,
    expected_revision: u64,
}

impl EditTransaction {
    #[cfg(test)]
    pub(super) fn shares_payload_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.before_text, &other.before_text)
            && Arc::ptr_eq(&self.after_text, &other.after_text)
    }

    pub fn new(
        snapshot: &DocumentSnapshot,
        after_text: impl Into<String>,
        after_selection: ByteSelection,
    ) -> Result<Self, EditingError> {
        if snapshot.read_only {
            return Err(EditingError::ReadOnly);
        }
        let after_text = after_text.into();
        after_selection.validate(&after_text)?;
        Ok(Self {
            before_text: Arc::clone(&snapshot.text),
            before_selection: snapshot.selection,
            after_text: Arc::from(after_text),
            after_selection,
            expected_revision: snapshot.revision,
        })
    }

    pub fn replace_selection(
        snapshot: &DocumentSnapshot,
        inserted: impl AsRef<str>,
    ) -> Result<Self, EditingError> {
        if snapshot.read_only {
            return Err(EditingError::ReadOnly);
        }
        let inserted = inserted.as_ref();
        let range = snapshot.selection.range();
        let remaining = snapshot.text.len() - (range.end - range.start);
        let capacity = remaining
            .checked_add(inserted.len())
            .ok_or(EditingError::TextLengthOverflow)?;
        let mut after_text = String::with_capacity(capacity);
        after_text.push_str(&snapshot.text[..range.start]);
        after_text.push_str(inserted);
        after_text.push_str(&snapshot.text[range.end..]);
        let insertion_end = range
            .start
            .checked_add(inserted.len())
            .ok_or(EditingError::TextLengthOverflow)?;
        Self::new(
            snapshot,
            after_text,
            ByteSelection::new(insertion_end, insertion_end),
        )
    }

    pub fn apply(&self, snapshot: &DocumentSnapshot) -> Result<DocumentSnapshot, EditingError> {
        self.check(
            snapshot,
            &self.before_text,
            self.before_selection,
            self.expected_revision,
        )?;
        if self.before_text == self.after_text {
            return DocumentSnapshot::from_shared_text(
                Arc::clone(&self.before_text),
                self.after_selection,
                snapshot.revision,
                snapshot.read_only,
            );
        }
        let revision = snapshot
            .revision
            .checked_add(1)
            .ok_or(EditingError::RevisionOverflow)?;
        DocumentSnapshot::from_shared_text(
            Arc::clone(&self.after_text),
            self.after_selection,
            revision,
            snapshot.read_only,
        )
    }

    fn check(
        &self,
        snapshot: &DocumentSnapshot,
        text: &str,
        selection: ByteSelection,
        revision: u64,
    ) -> Result<(), EditingError> {
        if snapshot.read_only {
            return Err(EditingError::ReadOnly);
        }
        if snapshot.revision != revision {
            return Err(EditingError::StaleRevision {
                expected: revision,
                actual: snapshot.revision,
            });
        }
        if snapshot.text() != text || snapshot.selection != selection {
            return Err(EditingError::PreimageMismatch);
        }
        Ok(())
    }

    pub(crate) fn history_reverse_at(&self, snapshot: &DocumentSnapshot) -> Self {
        /* 通常の選択移動を許しつつ、記録した選択を undo で復元する。 */
        Self {
            before_text: Arc::clone(&self.after_text),
            before_selection: snapshot.selection,
            after_text: Arc::clone(&self.before_text),
            after_selection: self.before_selection,
            expected_revision: snapshot.revision,
        }
    }

    pub(crate) fn history_redo_at(&self, snapshot: &DocumentSnapshot) -> Self {
        Self {
            before_selection: snapshot.selection,
            expected_revision: snapshot.revision,
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod selection_tests;

#[cfg(test)]
mod noop_tests;
