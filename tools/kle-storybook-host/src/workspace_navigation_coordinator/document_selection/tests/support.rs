use super::super::{
    DocumentOpenContext, DocumentSelectionReport, SelectionIntent, TextAccessPolicy,
};
use super::literals;
use crate::{
    AppGroupStore, CallerOwnedDocuments, TextTabGroup, TextTabGroups,
    WorkspaceNavigationCoordinator, WorkspaceSaveInput,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) struct Fixture {
    pub root: PathBuf,
    pub nav: WorkspaceNavigationCoordinator,
    pub groups: TextTabGroups,
    pub store: AppGroupStore,
    pub documents: CallerOwnedDocuments,
    pub workspace: WorkspaceSaveInput,
    pub error: Option<String>,
}

impl Fixture {
    fn new(root: &Path) -> TestResult<Self> {
        fs::create_dir_all(root.join("settings"))?;
        fs::create_dir_all(root.join("global"))?;
        fs::write(root.join("settings/settings.json"), literals::SETTINGS)?;
        fs::write(root.join("global/workspace.json"), literals::GLOBAL)?;
        Ok(Self {
            root: root.to_owned(),
            nav: WorkspaceNavigationCoordinator::new(),
            groups: TextTabGroups::new(groups()),
            store: AppGroupStore::new(
                root.join("settings/settings.json"),
                root.join("global/workspace.json"),
            ),
            documents: CallerOwnedDocuments::try_from_complete_documents(
                serde_json::from_str(literals::SETTINGS)?,
                serde_json::from_str(literals::GLOBAL)?,
            )?,
            workspace: WorkspaceSaveInput {
                root: Some("a".into()),
                temporary: false,
                expanded_directories: [PathBuf::from("x")].into(),
            },
            error: Some("old error".into()),
        })
    }

    pub fn select(
        &mut self,
        path: &Path,
        intent: SelectionIntent,
        read_only: bool,
    ) -> DocumentSelectionReport {
        self.nav.select_document(
            path,
            intent,
            DocumentOpenContext {
                groups: &self.groups,
                store: &self.store,
                documents: &mut self.documents,
                workspace: &mut self.workspace,
                settings_save_error: &mut self.error,
                policy: TextAccessPolicy { read_only },
            },
        )
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    pub fn write(&self, name: &str, bytes: &[u8]) -> TestResult<PathBuf> {
        let path = self.path(name);
        fs::create_dir_all(path.parent().ok_or("file parent")?)?;
        fs::write(&path, bytes)?;
        Ok(path)
    }

    pub fn seed_active(&mut self) -> TestResult<PathBuf> {
        let path = self.write("active.md", b"alpha")?;
        self.nav.select_filename(&path, false)?;
        self.nav.scroll_to_line = Some(37);
        self.nav.set_search_modal_open(true);
        Ok(path)
    }

    pub fn session_path(&self) -> TestResult<PathBuf> {
        Ok(self.store.workspace_state_path(Path::new("a"))?)
    }
}

pub(super) fn groups() -> Vec<TextTabGroup> {
    [
        ("g", "first", true, vec!["A", "A", "./A"]),
        ("g", "second", false, vec![]),
        ("demo", "demo", true, vec!["Katana://keep"]),
    ]
    .into_iter()
    .map(|(id, name, collapsed, members)| TextTabGroup {
        id: id.into(),
        name: name.into(),
        color_hex: "#123456".into(),
        collapsed,
        members: members.into_iter().map(str::to_owned).collect(),
    })
    .collect()
}

pub(super) fn with_fixture(operation: impl FnOnce(&mut Fixture) -> TestResult) -> TestResult {
    let directory = tempfile::tempdir()?;
    let result = Fixture::new(directory.path()).and_then(|mut f| operation(&mut f));
    match (result, directory.close()) {
        (result, Ok(())) => result,
        (Ok(()), Err(close)) => Err(close.into()),
        (Err(operation), Err(close)) => Err(format!("{operation}; cleanup: {close}").into()),
    }
}

pub(super) fn saved(report: DocumentSelectionReport) -> TestResult<crate::WorkspaceSaveReport> {
    Ok(report.append_save.ok_or("append SAVE missing")??)
}

pub(super) fn read(path: &Path) -> TestResult<serde_json::Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
