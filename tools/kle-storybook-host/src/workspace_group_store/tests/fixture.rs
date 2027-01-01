use super::*;
use crate::{TextTabGroup, TextTabGroups};

pub(super) struct Fixture {
    pub root: PathBuf,
    pub store: AppGroupStore,
    pub documents: CallerOwnedDocuments,
    pub registry: TextDocumentRegistry,
    pub workspace: WorkspaceSaveInput,
    pub groups: TextTabGroups,
    pub error: Option<String>,
}

impl Fixture {
    fn new(root: &Path) -> TestResult<Self> {
        let store = initialize_files(root)?;
        let documents = CallerOwnedDocuments::try_from_complete_documents(
            read_json(&store.settings_path)?,
            read_json(&store.global_path)?,
        )?;
        let registry = registry(root)?;
        Ok(Self {
            root: root.to_owned(),
            store,
            documents,
            registry,
            workspace: WorkspaceSaveInput {
                root: Some("a".into()),
                temporary: false,
                expanded_directories: [PathBuf::from("x"), PathBuf::from("x")].into(),
            },
            groups: groups(),
            error: Some("prior settings failure".into()),
        })
    }

    pub fn save(&mut self) -> TestResult<WorkspaceSaveReport> {
        Ok(self.store.save(
            &self.registry,
            &self.groups,
            &mut self.documents,
            &self.workspace,
            &mut self.error,
        )?)
    }

    pub fn literal(
        &mut self,
        snapshot: &RegistryPersistentSnapshot,
    ) -> TestResult<WorkspaceSaveReport> {
        Ok(self.store.save_snapshot(
            snapshot,
            &self.groups,
            &mut self.documents,
            &self.workspace,
            &mut self.error,
        )?)
    }

    pub fn session_path(&self) -> PathBuf {
        self.root.join("settings/workspaces/af63dc4c8601ec8c.json")
    }
}

pub(super) fn with_fixture(operation: impl FnOnce(&mut Fixture) -> TestResult) -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut fixture = Fixture::new(directory.path())?;
    let result = operation(&mut fixture);
    match (result, directory.close()) {
        (result, Ok(())) => result,
        (Ok(()), Err(error)) => Err(error.into()),
        (Err(operation), Err(close)) => Err(format!("{operation}; cleanup: {close}").into()),
    }
}

fn initialize_files(root: &Path) -> TestResult<AppGroupStore> {
    let settings = root.join("settings/settings.json");
    let global = root.join("global/workspace.json");
    fs::create_dir_all(root.join("settings"))?;
    fs::create_dir_all(root.join("global"))?;
    fs::write(&settings, literals::SETTINGS_BEFORE)?;
    fs::write(&global, literals::GLOBAL_BEFORE)?;
    fs::write(root.join("A"), "A disk")?;
    fs::write(root.join("B"), "B disk")?;
    Ok(AppGroupStore::new(settings, global))
}

fn registry(root: &Path) -> TestResult<TextDocumentRegistry> {
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&root.join("A"), false)?;
    registry.activate_text(&root.join("B"), true)?;
    Ok(registry)
}

pub(super) fn snapshot() -> RegistryPersistentSnapshot {
    RegistryPersistentSnapshot {
        documents: [("A", false), ("Katana://Guide", true), ("B", true)]
            .into_iter()
            .map(|(path, pinned)| PersistentDocument {
                raw_path: path.into(),
                pinned,
            })
            .collect(),
        raw_active_index: Some(1),
    }
}

fn groups() -> TextTabGroups {
    TextTabGroups::new(vec![
        group("empty", false, &[]),
        group("demo", true, &["Katana://Guide"]),
        group("g", false, &["missing", "A", "A"]),
        group("g", false, &["B"]),
    ])
}

fn group(id: &str, collapsed: bool, members: &[&str]) -> TextTabGroup {
    TextTabGroup {
        id: id.into(),
        name: id.into(),
        color_hex: "#112233".into(),
        collapsed,
        members: members.iter().map(|member| (*member).into()).collect(),
    }
}
