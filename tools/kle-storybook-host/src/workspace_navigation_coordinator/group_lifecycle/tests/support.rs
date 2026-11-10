use super::super::{GroupLifecycleAction, GroupLifecycleSave};
use super::{expected::Expected, literals};
use crate::{
    AppGroupStore, CallerOwnedDocuments, TextTabGroup, TextTabGroups,
    WorkspaceNavigationCoordinator, WorkspaceSaveInput, WorkspaceSaveReport,
};
use std::{fs, path::PathBuf};

pub type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub struct Fixture {
    pub root: PathBuf,
    pub nav: WorkspaceNavigationCoordinator,
    pub groups: TextTabGroups,
    pub store: AppGroupStore,
    pub documents: CallerOwnedDocuments,
    pub workspace: WorkspaceSaveInput,
    pub error: Option<String>,
    pub global_file: PathBuf,
}

impl Fixture {
    fn new(root: PathBuf) -> TestResult<Self> {
        let documents = initialize(&root)?;
        let store = AppGroupStore::new(
            root.join("settings/settings.json"),
            root.join("global/workspace.json"),
        );
        Ok(Self {
            global_file: root.join("global/workspace.json"),
            root,
            store,
            documents,
            nav: WorkspaceNavigationCoordinator::new(),
            groups: TextTabGroups::new(vec![group("g", &[]), group("g", &[])]),
            workspace: WorkspaceSaveInput {
                root: Some("a".into()),
                temporary: false,
                expanded_directories: [PathBuf::from("x")].into(),
            },
            error: Some("previous settings error".into()),
        })
    }

    pub fn apply(&mut self, action: GroupLifecycleAction) -> TestResult<WorkspaceSaveReport> {
        Ok(self.nav.apply_group_lifecycle(
            action,
            GroupLifecycleSave {
                groups: &mut self.groups,
                store: &self.store,
                documents: &mut self.documents,
                workspace: &self.workspace,
                settings_save_error: &mut self.error,
            },
        )?)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    pub fn session_path(&self) -> PathBuf {
        self.root.join("settings/workspaces/af63dc4c8601ec8c.json")
    }

    pub fn open(&mut self, names: &[&str]) -> TestResult {
        for name in names {
            let path = self.path(name);
            fs::write(&path, format!("{name} disk"))?;
            self.nav.select_filename(&path, *name == "C")?;
        }
        Ok(())
    }

    pub fn members(&self, names: &[&str]) -> Vec<String> {
        names
            .iter()
            .map(|name| self.path(name).display().to_string())
            .collect()
    }

    pub fn select(&mut self, name: &str) -> TestResult {
        self.nav.select_filename(&self.path(name), false)?;
        Ok(())
    }
}

fn initialize(root: &std::path::Path) -> TestResult<CallerOwnedDocuments> {
    fs::create_dir_all(root.join("settings"))?;
    fs::create_dir_all(root.join("global"))?;
    fs::write(root.join("settings/settings.json"), literals::SETTINGS)?;
    fs::write(root.join("global/workspace.json"), literals::GLOBAL)?;
    let settings = super::expected::read(&root.join("settings/settings.json"))?;
    let global = super::expected::read(&root.join("global/workspace.json"))?;
    assert_eq!(
        settings,
        serde_json::from_str::<serde_json::Value>(literals::SETTINGS)?
    );
    assert_eq!(
        global,
        serde_json::from_str::<serde_json::Value>(literals::GLOBAL)?
    );
    let documents =
        CallerOwnedDocuments::try_from_complete_documents(settings.clone(), global.clone())?;
    assert_eq!(documents.settings(), settings);
    assert_eq!(documents.global(), global);
    Ok(documents)
}

pub(super) fn with_context(operation: impl FnOnce(&mut Fixture) -> TestResult) -> TestResult {
    let dir = tempfile::tempdir()?;
    let result = Fixture::new(dir.path().to_owned()).and_then(|mut f| operation(&mut f));
    match (result, dir.close()) {
        (result, Ok(())) => result,
        (Ok(()), Err(error)) => Err(error.into()),
        (Err(operation), Err(close)) => Err(format!("{operation}; cleanup: {close}").into()),
    }
}

pub(super) fn group(id: &str, members: &[String]) -> TextTabGroup {
    TextTabGroup {
        id: id.into(),
        name: id.into(),
        color_hex: "#112233".into(),
        collapsed: false,
        members: members.to_vec(),
    }
}

pub(super) fn run(action: GroupLifecycleAction, groups: Vec<TextTabGroup>) -> TestResult {
    with_context(|f| {
        let report = f.apply(action)?;
        super::stages::success(&report);
        Expected::new(f, &[], None, groups).assert_all(f)
    })
}
