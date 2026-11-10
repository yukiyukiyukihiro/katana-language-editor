use crate::FormatSettings;
use crate::format_settings::{FormatConfigOrigin, RejectedFormatConfig, ResolvedFormatSettings};
use katana_language_editor::editing::{DocumentSnapshot, EditTransaction, EditingError};
use katana_language_editor::markdown::{
    MarkdownEditor, MarkdownFormattingError, MarkdownFormattingOutcome,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatPreparationKind {
    Disabled,
    Noop,
    Changed,
}

impl FormatPreparationKind {
    fn classify(enabled: bool, before: &str, after: &str) -> Self {
        if !enabled {
            Self::Disabled
        } else if before == after {
            Self::Noop
        } else {
            Self::Changed
        }
    }
}

#[derive(Debug)]
pub struct FormatPreparation {
    pub kind: FormatPreparationKind,
    pub origin: FormatConfigOrigin,
    pub rejected: Option<RejectedFormatConfig>,
    pub formatting: MarkdownFormattingOutcome,
    before: DocumentSnapshot,
    next_snapshot: Option<DocumentSnapshot>,
}

#[derive(Debug, thiserror::Error)]
pub enum FormatPreparationError {
    #[error(transparent)]
    Settings(#[from] katana_markdown_linter::Error),
    #[error(transparent)]
    Formatting(#[from] MarkdownFormattingError),
    #[error(transparent)]
    Editing(#[from] EditingError),
}

impl FormatSettings {
    pub fn prepare(
        &self,
        snapshot: &DocumentSnapshot,
    ) -> Result<FormatPreparation, FormatPreparationError> {
        let resolved = self.resolve()?;
        prepare_resolved(snapshot, resolved)
    }
}

impl FormatPreparation {
    /// 準備元と現在の文書を照合して候補を返します。保存や履歴の確定は行いません。
    pub fn candidate_for(
        &self,
        current: &DocumentSnapshot,
    ) -> Result<Option<DocumentSnapshot>, EditingError> {
        if current.is_read_only() {
            return Err(EditingError::ReadOnly);
        }
        if current.revision() != self.before.revision() {
            return Err(EditingError::StaleRevision {
                expected: self.before.revision(),
                actual: current.revision(),
            });
        }
        if current != &self.before {
            return Err(EditingError::PreimageMismatch);
        }
        Ok(self.next_snapshot.clone())
    }
}

fn prepare_resolved(
    snapshot: &DocumentSnapshot,
    resolved: ResolvedFormatSettings,
) -> Result<FormatPreparation, FormatPreparationError> {
    let formatting = MarkdownEditor::format(snapshot, resolved.enabled, &resolved.options)?;
    let kind =
        FormatPreparationKind::classify(resolved.enabled, snapshot.text(), formatting.content());
    let next_snapshot = match kind {
        FormatPreparationKind::Disabled => None,
        FormatPreparationKind::Noop => Some(snapshot.clone()),
        FormatPreparationKind::Changed => {
            let selection = snapshot
                .selection()
                .preserve_character_indices(snapshot.text(), formatting.content())?;
            Some(EditTransaction::new(snapshot, formatting.content(), selection)?.apply(snapshot)?)
        }
    };
    Ok(FormatPreparation {
        kind,
        origin: resolved.origin,
        rejected: resolved.rejected,
        formatting,
        before: snapshot.clone(),
        next_snapshot,
    })
}

#[cfg(test)]
#[path = "format_preparation_tests.rs"]
mod tests;
