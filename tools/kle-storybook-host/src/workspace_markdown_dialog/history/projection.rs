use super::actions::WorkspaceMarkdownHistoryActions;
use katana_ui_core::egui::text_command_surface::{KucDialogTarget, SearchResultRow};

#[derive(Debug)]
pub struct WorkspaceMarkdownHistoryProjection {
    pub(super) rows: Vec<SearchResultRow>,
    pub(super) actions: WorkspaceMarkdownHistoryActions,
}

impl WorkspaceMarkdownHistoryProjection {
    pub fn into_parts(self) -> (Vec<SearchResultRow>, WorkspaceMarkdownHistoryActions) {
        (self.rows, self.actions)
    }
}

pub(super) fn project(
    terms: &[String],
    revision: u64,
) -> Result<WorkspaceMarkdownHistoryProjection, super::model::WorkspaceMarkdownHistoryError> {
    let mut rows = Vec::with_capacity(terms.len());
    let mut targets = Vec::with_capacity(terms.len());
    for (ordinal, term) in terms.iter().enumerate() {
        let ordinal = u64::try_from(ordinal)
            .map_err(|_| super::model::WorkspaceMarkdownHistoryError::RowOverflow)?;
        let target = history_target(revision, ordinal);
        rows.push(history_row(target.clone(), term));
        targets.push((target, term.clone()));
    }
    Ok(WorkspaceMarkdownHistoryProjection {
        rows,
        actions: WorkspaceMarkdownHistoryActions { revision, targets },
    })
}

fn history_target(revision: u64, ordinal: u64) -> KucDialogTarget {
    let mut bytes = b"markdown-history".to_vec();
    bytes.extend_from_slice(&revision.to_be_bytes());
    bytes.extend_from_slice(&ordinal.to_be_bytes());
    KucDialogTarget::from_opaque_bytes(bytes)
}

fn history_row(target: KucDialogTarget, term: &str) -> SearchResultRow {
    SearchResultRow {
        target,
        label: term.to_owned(),
        auxiliary_label: None,
        snippet: None,
        highlights: Vec::new(),
        disabled: false,
    }
}
