use super::{
    KucDialogTarget, SearchResultRow, WorkspaceMarkdownResultSelection,
    WorkspaceMarkdownSelectionError,
};
use crate::{WorkspaceContentSearchReport, WorkspaceSearchSnapshot};
use katana_ui_core::egui::text_command_surface::SearchHighlightProjection;

pub(super) fn project(
    report: &WorkspaceContentSearchReport,
    revision: u64,
    labels: &super::WorkspaceMarkdownModeLabels<'_>,
    workspace: Option<&WorkspaceSearchSnapshot>,
) -> Result<(Vec<SearchResultRow>, WorkspaceMarkdownResultSelection), WorkspaceMarkdownSelectionError>
{
    let mut rows = Vec::with_capacity(report.hits.len());
    let mut targets = Vec::with_capacity(report.hits.len());
    for (ordinal, hit) in report.hits.iter().enumerate() {
        let ordinal =
            u64::try_from(ordinal).map_err(|_| WorkspaceMarkdownSelectionError::RowOverflow)?;
        let target = result_target(revision, ordinal);
        rows.push(project_row(target.clone(), hit, labels, workspace)?);
        targets.push((target, hit.path.clone(), hit.line_index));
    }
    Ok((rows, WorkspaceMarkdownResultSelection { revision, targets }))
}

fn project_row(
    target: KucDialogTarget,
    hit: &crate::WorkspaceContentHit,
    labels: &super::WorkspaceMarkdownModeLabels<'_>,
    workspace: Option<&WorkspaceSearchSnapshot>,
) -> Result<SearchResultRow, WorkspaceMarkdownSelectionError> {
    let logical_range = (hit.byte_range.start, hit.byte_range.end);
    let highlights = SearchHighlightProjection::new(&hit.snippet, &[logical_range])?
        .display_ranges()
        .to_vec();
    Ok(SearchResultRow {
        target,
        label: workspace
            .and_then(|workspace| hit.path.strip_prefix(&workspace.root).ok())
            .unwrap_or(&hit.path)
            .display()
            .to_string(),
        auxiliary_label: Some(format!(
            "{}{}",
            labels.line_prefix,
            hit.line_index
                .checked_add(1)
                .ok_or(WorkspaceMarkdownSelectionError::RowOverflow)?
        )),
        snippet: Some(hit.snippet.clone()),
        highlights,
        disabled: false,
    })
}

fn result_target(revision: u64, ordinal: u64) -> KucDialogTarget {
    let mut bytes = b"markdown-result".to_vec();
    bytes.extend_from_slice(&revision.to_be_bytes());
    bytes.extend_from_slice(&ordinal.to_be_bytes());
    KucDialogTarget::from_opaque_bytes(bytes)
}
