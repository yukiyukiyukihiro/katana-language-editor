use super::{TestResult, literals};
use crate::{AppGroupStore, BootstrapClipboard, CallerOwnedDocuments, TextAccessPolicy};
use crate::{WorkspaceBootstrapInput, WorkspaceSaveInput};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

pub(super) struct Fixture {
    pub directory: tempfile::TempDir,
    pub root: PathBuf,
    pub a: PathBuf,
    pub b: PathBuf,
    pub missing: PathBuf,
    pub settings: Value,
    pub global: Value,
}

impl Fixture {
    pub fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let root = directory.path().join("workspace");
        fs::create_dir(&root)?;
        let a = root.join("a.md");
        let b = root.join("b.md");
        fs::write(&a, "alpha\n")?;
        fs::write(&b, "beta\n")?;
        Ok(Self {
            missing: root.join("missing.md"),
            root,
            a,
            b,
            directory,
            settings: serde_json::from_str(literals::SETTINGS)?,
            global: serde_json::from_str(literals::GLOBAL)?,
        })
    }

    pub fn input(&self) -> TestResult<WorkspaceBootstrapInput> {
        Ok(WorkspaceBootstrapInput {
            documents: CallerOwnedDocuments::try_from_complete_documents(
                self.settings.clone(),
                self.global.clone(),
            )?,
            store: self.store(),
            workspace: WorkspaceSaveInput {
                root: Some(self.root.clone()),
                temporary: false,
                expanded_directories: HashSet::from([self.root.join("caller-expanded")]),
            },
            policy: TextAccessPolicy { read_only: true },
            persistent_snapshot: Vec::new(),
            clipboard: BootstrapClipboard::Disabled,
        })
    }

    pub fn store(&self) -> AppGroupStore {
        AppGroupStore::new(
            self.directory.path().join("settings.json"),
            self.directory.path().join("global.json"),
        )
    }

    pub fn state(&self, raw: &str) -> TestResult {
        let path = self.store().workspace_state_path(&self.root)?;
        fs::create_dir_all(path.parent().ok_or("state parent")?)?;
        fs::write(path, raw)?;
        Ok(())
    }

    pub fn legacy(&self, active: Option<usize>) -> Value {
        json!({"tabs":[self.a,self.b],"active_idx":active,"expanded_directories":["legacy-expanded"]})
    }

    pub fn v2(&self) -> Value {
        json!({"version":literals::NONSTANDARD_VERSION,
            "tabs":[{"path":self.missing,"pinned":false},{"path":self.a,"pinned":true},
                {"path":self.b,"pinned":false},{"path":self.a,"pinned":false}],
            "active_path":self.a,"expanded_directories":["v2-expanded"],
            "groups":[{"id":"g","name":"Group","color":"Red","color_hex":"#000000",
                "collapsed":true,"members":[self.a,self.missing,self.b,self.a]},
                {"id":"empty","name":"Empty","members":[self.missing]}],"future_session":true})
    }

    pub fn disk(&self, name: &str) -> TestResult<Value> {
        Ok(serde_json::from_slice(&fs::read(
            self.directory.path().join(name),
        )?)?)
    }
}
