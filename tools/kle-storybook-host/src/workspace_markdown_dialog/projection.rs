use super::{WorkspaceMarkdownDialogSession, history::WorkspaceMarkdownHistoryActions};
use crate::search_dialog_option::SearchDialogOption;
use katana_ui_core::egui::text_command_surface::{
    KucDialogControls, KucDialogTarget, SearchResultMode, SearchResultOption,
    SearchResultProjection, SearchResultRow, SelectionDialogEvent, SelectionDialogOperation,
    SelectionDialogProjection, SelectionDialogProjectionLease,
};
use std::path::PathBuf;

type VisibleHistoryProjection = (
    Vec<SearchResultRow>,
    Option<WorkspaceMarkdownHistoryActions>,
);

mod model;
mod rows;
pub use model::{
    WorkspaceMarkdownModeLabels, WorkspaceMarkdownModeProjection, WorkspaceMarkdownResultSelection,
    WorkspaceMarkdownSelectionError,
};

#[cfg(test)]
#[path = "projection_tests.rs"]
mod tests;

impl WorkspaceMarkdownDialogSession {
    pub fn project_mode(
        &self,
        revision: u64,
        labels: WorkspaceMarkdownModeLabels<'_>,
        workspace: Option<&crate::WorkspaceSearchSnapshot>,
    ) -> Result<WorkspaceMarkdownModeProjection, WorkspaceMarkdownSelectionError> {
        let (results, selection) =
            rows::project(self.search().report(), revision, &labels, workspace)?;
        let (history_rows, history) = self.project_visible_history(revision)?;
        let mode = SearchResultMode {
            target: WorkspaceMarkdownDialogSession::mode_target(),
            label: labels.mode.to_owned(),
            query: self.query().to_owned(),
            include: None,
            exclude: None,
            options: project_options(&self.options(), &labels),
            history: history_rows,
            results,
            searched: !self.query().is_empty(),
        };
        validate_kuc_rows(revision, mode.clone())?;
        Ok(WorkspaceMarkdownModeProjection {
            mode,
            results: selection,
            history,
        })
    }

    fn project_visible_history(
        &self,
        revision: u64,
    ) -> Result<VisibleHistoryProjection, WorkspaceMarkdownSelectionError> {
        if self.query().is_empty() {
            let (rows, actions) = self.project_history(revision)?.into_parts();
            Ok((rows, Some(actions)))
        } else {
            Ok((Vec::new(), None))
        }
    }
}

impl WorkspaceMarkdownResultSelection {
    pub fn resolve_selection(
        &self,
        event: &SelectionDialogEvent,
        expected_revision: u64,
    ) -> Result<(PathBuf, usize), WorkspaceMarkdownSelectionError> {
        self.validate_revision(event.revision, expected_revision)?;
        let SelectionDialogOperation::ResultSelected { mode, target } = &event.operation else {
            return Err(WorkspaceMarkdownSelectionError::UnsupportedOperation);
        };
        if mode != &WorkspaceMarkdownDialogSession::mode_target() {
            return Err(WorkspaceMarkdownSelectionError::UnknownMode);
        }
        self.targets
            .iter()
            .find_map(|(known, path, line)| (known == target).then(|| (path.clone(), *line)))
            .ok_or(WorkspaceMarkdownSelectionError::UnknownTarget)
    }

    fn validate_revision(
        &self,
        received: u64,
        expected_revision: u64,
    ) -> Result<(), WorkspaceMarkdownSelectionError> {
        if self.revision != expected_revision {
            return Err(WorkspaceMarkdownSelectionError::StaleRevision {
                expected: expected_revision,
                received: self.revision,
            });
        }
        if received != expected_revision {
            return Err(WorkspaceMarkdownSelectionError::StaleRevision {
                expected: expected_revision,
                received,
            });
        }
        Ok(())
    }
}

fn project_options(
    options: &crate::WorkspaceContentOptions,
    labels: &WorkspaceMarkdownModeLabels<'_>,
) -> Vec<SearchResultOption> {
    [
        (
            SearchDialogOption::MatchCase,
            labels.match_case,
            options.case_sensitive,
        ),
        (
            SearchDialogOption::MatchWord,
            labels.match_word,
            options.whole_word,
        ),
        (
            SearchDialogOption::UseRegex,
            labels.use_regex,
            options.regex,
        ),
    ]
    .into_iter()
    .map(|(option, label, selected)| SearchResultOption {
        target: option.target(),
        label: label.to_owned(),
        enabled: true,
        selected,
    })
    .collect()
}

fn validate_kuc_rows(
    revision: u64,
    mode: SearchResultMode,
) -> Result<(), WorkspaceMarkdownSelectionError> {
    let projection = SearchResultProjection {
        modes: vec![mode.clone()],
        active_mode: mode.target,
    };
    let controls = KucDialogControls {
        cancel: String::new(),
        select: String::new(),
        search: String::new(),
        include: String::new(),
        exclude: String::new(),
        clear_history: String::new(),
        delete_history: String::new(),
        empty: String::new(),
    };
    SelectionDialogProjectionLease::new(
        revision,
        String::new(),
        controls,
        SelectionDialogProjection::Search(projection),
    )?;
    Ok(())
}
