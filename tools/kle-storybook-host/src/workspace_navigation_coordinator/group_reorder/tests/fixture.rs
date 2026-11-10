use super::{TestResult, literals, model};
use crate::{AppGroupStore, CallerOwnedDocuments, FunctionalEditorHost, TextTabGroups};
use crate::{WorkspaceNavigationCoordinator, WorkspaceSaveInput};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct Fixture {
    pub root: PathBuf,
    pub nav: WorkspaceNavigationCoordinator,
    pub groups: TextTabGroups,
    pub store: AppGroupStore,
    pub documents: CallerOwnedDocuments,
    pub workspace: WorkspaceSaveInput,
    pub error: Option<String>,
    pub hosts: Vec<(PathBuf, FunctionalEditorHost)>,
}

impl Fixture {
    fn new(root: PathBuf) -> TestResult<Self> {
        let documents = initialize(&root)?;
        let store = AppGroupStore::new(
            root.join("settings/settings.json"),
            root.join("global.json"),
        );
        let mut fixture = Self {
            root,
            documents,
            store,
            nav: WorkspaceNavigationCoordinator::new(),
            groups: TextTabGroups::new(Vec::new()),
            hosts: Vec::new(),
            workspace: WorkspaceSaveInput {
                root: Some("a".into()),
                temporary: false,
                expanded_directories: [PathBuf::from("x")].into(),
            },
            error: Some("previous settings error".into()),
        };
        fixture.seed_recent()?;
        Ok(fixture)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    pub fn raw(&self, name: &str) -> PathBuf {
        if name == "Demo" {
            "Katana://Demo/a.md".into()
        } else {
            self.path(name)
        }
    }

    pub fn destinations(&self) -> [PathBuf; 3] {
        [
            self.path("settings/settings.json"),
            self.path("global.json"),
            self.path("settings/workspaces/af63dc4c8601ec8c.json"),
        ]
    }

    pub fn open(&mut self, names: &[&str]) -> TestResult {
        for name in names {
            let path = self.path(name);
            fs::write(&path, format!("{name} disk"))?;
            self.nav.select_filename(&path, *name == "C")?;
            let host = self.nav.active_host().ok_or("loaded host absent")?.clone();
            self.hosts.push((path, host));
        }
        Ok(())
    }

    pub fn b0(&mut self) -> TestResult {
        self.open(&["A", "B", "C"])?;
        self.nav.select_filename(&self.path("B"), false)?;
        self.groups = TextTabGroups::new(model::b0(self));
        Ok(())
    }

    fn seed_recent(&mut self) -> TestResult {
        let path = self.path("q");
        fs::write(&path, "q disk")?;
        for pinned in [true, false] {
            self.nav.registry.activate_text(&path, false)?;
            if pinned {
                assert_eq!(self.nav.registry.toggle_pin(0), Some(true));
            }
            assert_eq!(self.nav.registry.force_close(0), Some(path.clone()));
        }
        Ok(())
    }
}

fn initialize(root: &Path) -> TestResult<CallerOwnedDocuments> {
    fs::create_dir_all(root.join("settings/workspaces"))?;
    fs::write(root.join("settings/settings.json"), literals::SETTINGS)?;
    fs::write(root.join("global.json"), literals::GLOBAL)?;
    fs::write(
        root.join("settings/workspaces/af63dc4c8601ec8c.json"),
        literals::SENTINEL,
    )?;
    let settings = super::filesystem::read_json(&root.join("settings/settings.json"))?;
    let global = super::filesystem::read_json(&root.join("global.json"))?;
    Ok(CallerOwnedDocuments::try_from_complete_documents(
        settings, global,
    )?)
}

pub(super) fn with_fixture(operation: impl FnOnce(&mut Fixture) -> TestResult) -> TestResult {
    let directory = tempfile::tempdir()?;
    let result = Fixture::new(directory.path().to_owned()).and_then(|mut f| operation(&mut f));
    match (result, directory.close()) {
        (result, Ok(())) => result,
        (Ok(()), Err(error)) => Err(error.into()),
        (Err(operation), Err(cleanup)) => Err(format!("{operation}; cleanup: {cleanup}").into()),
    }
}
