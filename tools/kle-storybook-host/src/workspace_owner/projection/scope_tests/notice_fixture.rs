use super::notice_batches;
use super::replacement::{TestResult, disk};
use crate::{
    AppGroupStore, CallerOwnedDocuments, DocumentState, FunctionalEditorHost, TextAccessPolicy,
    TextTabGroups, WorkspaceAppOwner, WorkspaceEffectLog, WorkspaceLeaseProvider,
    WorkspaceNavigationCoordinator, WorkspaceOwnerContext, WorkspaceSaveInput,
};
use serde_json::json;
use std::{cell::RefCell, fs, path::Path, rc::Rc};

pub(super) const INITIAL: &str = "abc";
pub(super) const EDITED: &str = "abc edited";
pub(super) const FOREIGN: &str = "external writer";

pub(super) struct NoticeCase {
    pub owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub host: FunctionalEditorHost,
    pub log: WorkspaceEffectLog,
    pub directory: tempfile::TempDir,
}

impl NoticeCase {
    pub fn new(read_only: bool) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        fs::write(directory.path().join("a.md"), INITIAL)?;
        let mut coordinator = WorkspaceNavigationCoordinator::new();
        coordinator.select_filename(&directory.path().join("a.md"), read_only)?;
        let host = coordinator.active_host().ok_or("host missing")?.clone();
        let owner = Rc::new(RefCell::new(WorkspaceAppOwner::new(
            coordinator,
            context(directory.path(), read_only)?,
        )));
        let log = WorkspaceLeaseProvider::new(Rc::clone(&owner)).effect_log()?;
        *host.effect_error_slot().borrow_mut() = Some("existing notice".into());
        Ok(Self {
            owner,
            host,
            log,
            directory,
        })
    }

    pub fn replace(&self) -> TestResult<FunctionalEditorHost> {
        let mut owner = self.owner.try_borrow_mut()?;
        let index = owner
            .view()
            .raw_active_index
            .ok_or("active index missing")?;
        owner.force_close_document(index)?.binding_epoch?;
        owner
            .select_document(
                &self.directory.path().join("a.md"),
                crate::SelectionIntent::Foreground,
            )?
            .binding_epoch?;
        let host = owner
            .coordinator
            .active_host()
            .ok_or("replacement missing")?
            .clone();
        *host.effect_error_slot().borrow_mut() = Some("new-notice".into());
        Ok(host)
    }

    pub fn write(&self, text: &str) -> TestResult {
        fs::write(self.directory.path().join("a.md"), text)?;
        Ok(())
    }

    pub fn read(&self) -> TestResult<String> {
        Ok(fs::read_to_string(self.directory.path().join("a.md"))?)
    }

    pub fn dirty() -> TestResult<Self> {
        let case = Self::new(false)?;
        case.dispatch(notice_batches::edit(EDITED))?;
        assert!(case.host.state().dirty);
        assert_eq!(case.host.last_effect_error(), None);
        Ok(case)
    }

    pub fn assert_notice(&self, expected: Option<&str>) {
        let notice = self.host.last_effect_error();
        assert_eq!(notice.as_deref(), expected);
        let status = crate::status::StatusProjection::for_document(
            self.host.state().dirty,
            notice.as_deref(),
        );
        let labels: Vec<_> = status
            .segments()
            .iter()
            .map(|segment| segment.accessibility_label_text())
            .collect();
        let message = format!("Status message: {}", expected.unwrap_or("Ready"));
        assert_eq!(labels[0], message);
    }
}

fn context(root: &Path, read_only: bool) -> TestResult<WorkspaceOwnerContext> {
    let settings = json!({"workspace":{"open_tabs":[],"active_tab_idx":0}});
    let global =
        json!({"persisted":[],"histories":[],"open_workspace_tabs":[],"active_workspace":null});
    fs::write(root.join("settings.json"), serde_json::to_vec(&settings)?)?;
    fs::write(root.join("global.json"), serde_json::to_vec(&global)?)?;
    Ok(WorkspaceOwnerContext {
        groups: TextTabGroups::new(Vec::new()),
        store: AppGroupStore::new(root.join("settings.json"), root.join("global.json")),
        documents: CallerOwnedDocuments::try_from_complete_documents(settings, global)?,
        workspace: WorkspaceSaveInput {
            root: Some(root.to_owned()),
            ..Default::default()
        },
        settings_save_error: None,
        policy: TextAccessPolicy { read_only },
    })
}

pub(super) struct Snapshot {
    state: DocumentState,
    notice: Option<String>,
    disk: Vec<(std::path::PathBuf, Vec<u8>)>,
}

impl Snapshot {
    pub fn capture(case: &NoticeCase) -> TestResult<Self> {
        Ok(Self {
            state: case.host.state(),
            notice: case.host.last_effect_error(),
            disk: disk(case.directory.path())?,
        })
    }

    pub fn unchanged(&self, case: &NoticeCase) -> TestResult {
        assert_eq!(case.host.state(), self.state);
        assert_eq!(case.host.last_effect_error(), self.notice);
        assert_eq!(disk(case.directory.path())?, self.disk);
        assert!(case.log.take().is_none());
        Ok(())
    }
}
