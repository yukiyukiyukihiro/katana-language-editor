use super::input;
use crate::{
    WorkspaceContentOptions, WorkspaceMarkdownSearchInput, WorkspaceMarkdownSearchOutcome,
    WorkspaceMarkdownSearchState, WorkspaceMarkdownSearchTrigger, WorkspaceSearchSnapshot,
};
use katana_ui_core::egui::text_command_surface::SelectionDialogEvent;

#[derive(Debug, Default)]
pub struct WorkspaceMarkdownDialogSession {
    pub(super) query: String,
    pub(super) options: WorkspaceContentOptions,
    pub(super) search: WorkspaceMarkdownSearchState,
}

struct StagedInput {
    query: String,
    options: WorkspaceContentOptions,
    changed: bool,
    submitted: bool,
}

impl WorkspaceMarkdownDialogSession {
    pub(crate) fn validate_input_frame(
        events: &[SelectionDialogEvent],
        expected_revision: u64,
    ) -> Result<(), input::WorkspaceMarkdownDialogError> {
        input::validate_events(events, expected_revision).map(|_| ())
    }

    pub fn query(&self) -> &str {
        &self.query
    }
    pub fn options(&self) -> WorkspaceContentOptions {
        self.options
    }
    pub fn search(&self) -> &WorkspaceMarkdownSearchState {
        &self.search
    }

    pub fn apply_input_frame(
        &mut self,
        events: &[SelectionDialogEvent],
        expected_revision: u64,
        workspace: Option<&WorkspaceSearchSnapshot>,
    ) -> Result<WorkspaceMarkdownSearchOutcome, input::WorkspaceMarkdownDialogError> {
        let inputs = input::validate_events(events, expected_revision)?;
        let staged = stage_input(&self.query, self.options, inputs);
        self.commit_input(staged, workspace)
    }

    fn commit_input(
        &mut self,
        staged: StagedInput,
        workspace: Option<&WorkspaceSearchSnapshot>,
    ) -> Result<WorkspaceMarkdownSearchOutcome, input::WorkspaceMarkdownDialogError> {
        let trigger = trigger(staged.changed, staged.submitted);
        let outcome = self.search.update(
            WorkspaceMarkdownSearchInput {
                query: &staged.query,
                options: staged.options,
                workspace,
            },
            trigger,
        )?;
        self.query = staged.query;
        self.options = staged.options;
        Ok(outcome)
    }

    pub fn clear_workspace_results(&mut self) {
        self.search.clear_workspace_results();
    }
}

fn stage_input(
    current_query: &str,
    current_options: WorkspaceContentOptions,
    inputs: Vec<input::ValidatedInput>,
) -> StagedInput {
    let mut staged = StagedInput {
        query: current_query.to_owned(),
        options: current_options,
        changed: false,
        submitted: false,
    };
    apply_validated_inputs(&mut staged, inputs);
    staged
}

fn apply_validated_inputs(staged: &mut StagedInput, inputs: Vec<input::ValidatedInput>) {
    for input in inputs {
        match input {
            input::ValidatedInput::Query(value) => {
                staged.query = value;
                staged.changed = true;
            }
            input::ValidatedInput::Option(option, selected) => {
                staged.options = input::apply_option(staged.options, option, selected);
                staged.changed = true;
            }
            input::ValidatedInput::Submit => staged.submitted = true,
        }
    }
}

fn trigger(changed: bool, submitted: bool) -> WorkspaceMarkdownSearchTrigger {
    if changed {
        WorkspaceMarkdownSearchTrigger::InputChanged
    } else if submitted {
        WorkspaceMarkdownSearchTrigger::Submitted
    } else {
        WorkspaceMarkdownSearchTrigger::Passive
    }
}
