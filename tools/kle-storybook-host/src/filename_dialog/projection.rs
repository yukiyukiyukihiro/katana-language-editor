mod model;
mod rows;
mod selection;

#[cfg(test)]
mod tests;

pub use model::{
    FilenameDialogLabels, FilenameDialogProjection, FilenameDialogProjectionError,
    FilenameDialogSelection,
};

use super::FilenameDialogSession;
use super::identity::FilenameSearchOption;
use crate::filename_search::FilenameWorkspace;
use katana_ui_core::egui::text_command_surface::{
    SearchResultMode, SearchResultOption, SearchResultProjection, SearchResultRow,
    SelectionDialogProjection, SelectionDialogProjectionLease,
};

impl FilenameDialogSession {
    pub fn project(
        &self,
        revision: u64,
        labels: &FilenameDialogLabels,
        workspace: Option<&FilenameWorkspace>,
    ) -> Result<FilenameDialogProjection, FilenameDialogProjectionError> {
        let (mode, selection) = self.project_mode_parts(revision, labels, workspace)?;
        let projection = SearchResultProjection {
            modes: vec![mode],
            active_mode: FilenameDialogSession::mode_target(),
        };
        let lease = SelectionDialogProjectionLease::new(
            revision,
            labels.title.clone(),
            labels.controls.clone(),
            SelectionDialogProjection::Search(projection),
        )?;
        Ok(FilenameDialogProjection { lease, selection })
    }

    pub(crate) fn project_mode_parts(
        &self,
        revision: u64,
        labels: &FilenameDialogLabels,
        workspace: Option<&FilenameWorkspace>,
    ) -> Result<(SearchResultMode, FilenameDialogSelection), FilenameDialogProjectionError> {
        let (results, selection) = rows::project(self.search().results(), revision, workspace)?;
        Ok((self.project_mode(labels, results), selection))
    }

    fn project_mode(
        &self,
        labels: &FilenameDialogLabels,
        results: Vec<SearchResultRow>,
    ) -> SearchResultMode {
        SearchResultMode {
            target: FilenameDialogSession::mode_target(),
            label: labels.mode.clone(),
            query: self.query().to_owned(),
            include: Some(self.include().to_owned()),
            exclude: Some(self.exclude().to_owned()),
            options: self.project_options(labels),
            history: Vec::new(),
            results,
            searched: !self.query().is_empty(),
        }
    }

    fn project_options(&self, labels: &FilenameDialogLabels) -> Vec<SearchResultOption> {
        [
            FilenameSearchOption::MatchCase,
            FilenameSearchOption::MatchWord,
            FilenameSearchOption::UseRegex,
        ]
        .into_iter()
        .map(|option| self.project_option(option, labels))
        .collect()
    }

    fn project_option(
        &self,
        option: FilenameSearchOption,
        labels: &FilenameDialogLabels,
    ) -> SearchResultOption {
        let options = self.options();
        let (label, selected) = match option {
            FilenameSearchOption::MatchCase => (&labels.match_case, options.case_sensitive),
            FilenameSearchOption::MatchWord => (&labels.match_word, options.whole_word),
            FilenameSearchOption::UseRegex => (&labels.use_regex, options.regex),
        };
        SearchResultOption {
            target: option.target(),
            label: label.clone(),
            enabled: true,
            selected,
        }
    }
}
