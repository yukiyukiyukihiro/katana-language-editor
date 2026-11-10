use super::projection_key::ProjectionKey;
use super::{DialogMode, WorkspaceDialogError, WorkspaceDialogLabels, WorkspaceSearchDialog};
use crate::workspace_markdown_dialog::{
    WorkspaceMarkdownDialogSession, WorkspaceMarkdownHistoryActions, WorkspaceMarkdownModeLabels,
    WorkspaceMarkdownResultSelection,
};
use crate::{FilenameDialogSelection, FilenameDialogSession, WorkspaceSearchSnapshot};
use katana_ui_core::egui::text_command_surface::{
    SearchFilterValidity, SearchModePresentation, SearchResultProjection,
    SelectionDialogProjection, SelectionDialogProjectionLease,
};

#[derive(Debug)]
pub(super) struct DisplayedDialog {
    pub revision: u64,
    pub open: bool,
    pub active_mode: DialogMode,
    pub filename: FilenameDialogSelection,
    pub markdown: WorkspaceMarkdownResultSelection,
    pub history: Option<WorkspaceMarkdownHistoryActions>,
}

impl WorkspaceSearchDialog {
    pub fn project(
        &mut self,
        labels: &WorkspaceDialogLabels,
        workspace: Option<&WorkspaceSearchSnapshot>,
        open: bool,
    ) -> Result<SelectionDialogProjectionLease, WorkspaceDialogError> {
        let key = self.projection_key(labels, workspace, open)?;
        self.issue_projection(labels, workspace, open, key)
    }

    pub fn project_if_changed(
        &mut self,
        labels: &WorkspaceDialogLabels,
        workspace: Option<&WorkspaceSearchSnapshot>,
        open: bool,
    ) -> Result<Option<SelectionDialogProjectionLease>, WorkspaceDialogError> {
        let key = self.projection_key(labels, workspace, open)?;
        if self.projected_key.as_ref() == Some(&key) {
            return Ok(None);
        }
        self.issue_projection(labels, workspace, open, key)
            .map(Some)
    }

    fn projection_key(
        &mut self,
        labels: &WorkspaceDialogLabels,
        workspace: Option<&WorkspaceSearchSnapshot>,
        open: bool,
    ) -> Result<ProjectionKey, WorkspaceDialogError> {
        if open {
            self.refresh_active(self.revision, workspace)?;
        }
        Ok(ProjectionKey::capture(self, labels, workspace, open))
    }

    fn issue_projection(
        &mut self,
        labels: &WorkspaceDialogLabels,
        workspace: Option<&WorkspaceSearchSnapshot>,
        open: bool,
        key: ProjectionKey,
    ) -> Result<SelectionDialogProjectionLease, WorkspaceDialogError> {
        let revision = self
            .revision
            .checked_add(1)
            .ok_or(WorkspaceDialogError::RevisionOverflow)?;
        let (lease, displayed) = self.prepare_display(revision, labels, workspace, open)?;
        self.displayed = Some(displayed);
        self.revision = revision;
        self.projected_key = Some(key);
        Ok(lease)
    }

    fn prepare_display(
        &self,
        revision: u64,
        labels: &WorkspaceDialogLabels,
        workspace: Option<&WorkspaceSearchSnapshot>,
        open: bool,
    ) -> Result<(SelectionDialogProjectionLease, DisplayedDialog), WorkspaceDialogError> {
        let (filename, filename_targets) =
            self.filename
                .project_mode_parts(revision, &labels.filename, workspace)?;
        let markdown = self
            .markdown
            .project_mode(revision, markdown_labels(labels), workspace)?;
        let projection = SearchResultProjection {
            modes: vec![filename, markdown.mode],
            active_mode: self.active_mode.target(),
        };
        let lease = self.dialog_lease(revision, labels, projection, open)?;
        let displayed = DisplayedDialog {
            revision,
            open,
            active_mode: self.active_mode,
            filename: filename_targets,
            markdown: markdown.results,
            history: markdown.history,
        };
        Ok((lease, displayed))
    }

    fn refresh_active(
        &mut self,
        revision: u64,
        workspace: Option<&WorkspaceSearchSnapshot>,
    ) -> Result<(), WorkspaceDialogError> {
        match self.active_mode {
            DialogMode::Filename => {
                self.filename.apply_input_frame(&[], revision, workspace)?;
            }
            DialogMode::Markdown => {
                self.markdown.apply_input_frame(&[], revision, workspace)?;
            }
        }
        Ok(())
    }
    fn dialog_lease(
        &self,
        revision: u64,
        labels: &WorkspaceDialogLabels,
        projection: SearchResultProjection,
        open: bool,
    ) -> Result<SelectionDialogProjectionLease, WorkspaceDialogError> {
        let filename = filename_presentation(&self.filename, labels);
        let markdown = SearchModePresentation::new()
            .query_hint(labels.markdown_query_hint.clone())
            .history_heading(labels.markdown_history_heading.clone());
        Ok(SelectionDialogProjectionLease::new(
            revision,
            labels.filename.title.clone(),
            labels.filename.controls.clone(),
            SelectionDialogProjection::Search(projection),
        )?
        .search_mode_presentation(FilenameDialogSession::mode_target(), filename)?
        .search_mode_presentation(WorkspaceMarkdownDialogSession::mode_target(), markdown)?
        .open(open))
    }
}

fn filename_presentation(
    session: &FilenameDialogSession,
    labels: &WorkspaceDialogLabels,
) -> SearchModePresentation {
    let plan = session.search().plan();
    SearchModePresentation::new()
        .query_hint(labels.filename_query_hint.clone())
        .include_hint(labels.filename_include_hint.clone())
        .exclude_hint(labels.filename_exclude_hint.clone())
        .include_validity(filter_validity(plan.include_issues().is_empty()))
        .exclude_validity(filter_validity(plan.exclude_issues().is_empty()))
}

fn filter_validity(valid: bool) -> SearchFilterValidity {
    if valid {
        SearchFilterValidity::Valid
    } else {
        SearchFilterValidity::Invalid
    }
}

fn markdown_labels(labels: &WorkspaceDialogLabels) -> WorkspaceMarkdownModeLabels<'_> {
    WorkspaceMarkdownModeLabels {
        mode: &labels.markdown_mode,
        match_case: &labels.filename.match_case,
        match_word: &labels.filename.match_word,
        use_regex: &labels.filename.use_regex,
        line_prefix: &labels.markdown_line_prefix,
    }
}
