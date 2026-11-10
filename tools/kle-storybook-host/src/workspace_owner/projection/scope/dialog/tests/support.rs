use super::WorkspaceEffectScope;
use crate::workspace_owner::projection::tests::fixture::Fixture;
use crate::{
    WorkspaceAppOwner, WorkspaceDialogLabels, WorkspaceLeaseProvider, WorkspaceSearchDialog,
};
use katana_ui_core::egui::text_command_surface::{
    KucDialogControls, SelectionDialogEvent, SelectionDialogOperation,
};
use std::{cell::RefCell, rc::Rc};

pub(super) type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) struct Case {
    pub owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub provider: WorkspaceLeaseProvider,
    _directory: tempfile::TempDir,
}

impl Case {
    pub fn new(raw: Option<usize>) -> TestResult<Self> {
        let fixture = Fixture::new(raw)?;
        let owner = Rc::new(RefCell::new(fixture.owner));
        owner
            .borrow_mut()
            .set_search_modal_open(true)?
            .binding_epoch?;
        let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner)).with_search_dialog(
            Rc::new(RefCell::new(WorkspaceSearchDialog::default())),
            None,
        );
        let _dialog = provider
            .project_search_dialog(&labels())?
            .ok_or("dialog lease")?;
        let _document = provider.issue()?;
        Ok(Self {
            owner,
            provider,
            _directory: fixture.directory,
        })
    }

    pub fn scope(&self) -> TestResult<WorkspaceEffectScope> {
        let owner = self.owner.borrow();
        Ok(self
            .provider
            .effect_scope(&owner, &owner.binding_stamp()?, owner.projection.revision))
    }

    pub fn host(&self) -> TestResult<crate::FunctionalEditorHost> {
        self.owner
            .borrow()
            .coordinator
            .active_host()
            .cloned()
            .ok_or_else(|| "host".into())
    }

    pub fn assert_no_dialog_outcomes(&self) -> TestResult {
        assert!(
            self.provider
                .search_dialog_log()
                .ok_or("dialog log")?
                .drain()
                .is_empty()
        );
        Ok(())
    }
}

pub(super) fn empty() -> crate::event_batch::EventBatch {
    crate::event_batch::EventBatch {
        text: Vec::new(),
        toolbar: Vec::new(),
        search: Vec::new(),
    }
}

pub(super) fn event(operation: SelectionDialogOperation) -> SelectionDialogEvent {
    SelectionDialogEvent {
        revision: 1,
        occurrence: 1,
        operation,
    }
}

fn labels() -> WorkspaceDialogLabels {
    WorkspaceDialogLabels {
        filename: crate::FilenameDialogLabels {
            title: "Search".into(),
            mode: "Filename".into(),
            match_case: "Case".into(),
            match_word: "Word".into(),
            use_regex: "Regex".into(),
            controls: KucDialogControls {
                cancel: "Cancel".into(),
                select: "Select".into(),
                search: "Search".into(),
                include: "Include".into(),
                exclude: "Exclude".into(),
                clear_history: "Clear".into(),
                delete_history: "Delete".into(),
                empty: "Empty".into(),
            },
        },
        filename_query_hint: "Filename query".into(),
        filename_include_hint: "Include".into(),
        filename_exclude_hint: "Exclude".into(),
        markdown_mode: "Markdown".into(),
        markdown_query_hint: "Markdown query".into(),
        markdown_history_heading: "History".into(),
        markdown_line_prefix: "Ln ".into(),
    }
}
