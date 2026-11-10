//! UI-neutral, revision-checked document editing primitives.

mod error;
mod history;
mod selection;
mod timeline;
mod transaction;

pub use error::EditingError;
pub use history::EditingHistory;
pub use timeline::{EditingTimeline, HistoryTimeError};
pub use transaction::EditTransaction;

use std::sync::Arc;

/// A pair of UTF-8 byte offsets representing an editor selection.
///
/// ```
/// use katana_language_editor::editing::ByteSelection;
/// let selection = ByteSelection::new(2, 5);
/// assert_eq!(selection.range(), 2..5);
/// ```
///
/// External callers must use [`ByteSelection::new`]:
///
/// ```compile_fail
/// use katana_language_editor::editing::ByteSelection;
/// let _ = ByteSelection { anchor: 2, focus: 5 };
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteSelection {
    pub anchor: usize,
    pub focus: usize,
}

impl ByteSelection {
    pub const fn new(anchor: usize, focus: usize) -> Self {
        Self { anchor, focus }
    }

    pub const fn anchor(self) -> usize {
        self.anchor
    }

    pub const fn focus(self) -> usize {
        self.focus
    }

    pub fn validate(self, text: &str) -> Result<Self, EditingError> {
        for offset in [self.anchor, self.focus] {
            if offset > text.len() || !text.is_char_boundary(offset) {
                return Err(EditingError::InvalidByteOffset {
                    offset,
                    len: text.len(),
                });
            }
        }
        Ok(self)
    }

    pub const fn range(self) -> std::ops::Range<usize> {
        let start = if self.anchor < self.focus {
            self.anchor
        } else {
            self.focus
        };
        let end = if self.anchor > self.focus {
            self.anchor
        } else {
            self.focus
        };
        start..end
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSnapshot {
    text: Arc<str>,
    selection: ByteSelection,
    revision: u64,
    read_only: bool,
}

impl DocumentSnapshot {
    pub fn new(
        text: impl Into<String>,
        selection: ByteSelection,
        revision: u64,
        read_only: bool,
    ) -> Result<Self, EditingError> {
        let text = text.into();
        let selection = selection.validate(&text)?;
        Ok(Self {
            text: Arc::from(text),
            selection,
            revision,
            read_only,
        })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn with_selection(&self, selection: ByteSelection) -> Result<Self, EditingError> {
        Self::from_shared_text(
            Arc::clone(&self.text),
            selection,
            self.revision,
            self.read_only,
        )
    }

    fn from_shared_text(
        text: Arc<str>,
        selection: ByteSelection,
        revision: u64,
        read_only: bool,
    ) -> Result<Self, EditingError> {
        let selection = selection.validate(&text)?;
        Ok(Self {
            text,
            selection,
            revision,
            read_only,
        })
    }
    pub const fn selection(&self) -> ByteSelection {
        self.selection
    }
    pub const fn revision(&self) -> u64 {
        self.revision
    }
    pub const fn is_read_only(&self) -> bool {
        self.read_only
    }

    pub const fn read_only(&self) -> bool {
        self.is_read_only()
    }
}

#[cfg(test)]
mod tests;
