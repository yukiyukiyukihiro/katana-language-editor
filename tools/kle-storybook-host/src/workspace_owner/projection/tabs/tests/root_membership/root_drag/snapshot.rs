use super::{Scenario, TestResult};
use crate::{CallerOwnedDocuments, TextTabGroup, WorkspaceDocumentView};
use std::path::{Path, PathBuf};

type DocumentBytes = Vec<(PathBuf, Vec<u8>)>;

#[path = "snapshot/disk.rs"]
mod disk;
#[path = "snapshot/loaded.rs"]
mod loaded;

use disk::Disk;
use loaded::LoadedHosts;

pub(super) struct Snapshot {
    model: uuid::Uuid,
    binding: u64,
    documents: Vec<WorkspaceDocumentView>,
    active: Option<usize>,
    groups: Vec<TextTabGroup>,
    settings: CallerOwnedDocuments,
    disk: Disk,
    bodies: DocumentBytes,
    hosts: LoadedHosts,
}

impl Snapshot {
    pub(super) fn groups(&self) -> &[TextTabGroup] {
        &self.groups
    }

    pub(super) fn capture(scenario: &Scenario) -> TestResult<Self> {
        let owner = scenario.owner.borrow();
        let view = owner.view();
        let root = scenario.path.parent().ok_or("fixture root missing")?;
        Ok(Self {
            model: owner.tab_model_generation(),
            binding: view.binding_epoch?,
            documents: view.documents,
            active: view.raw_active_index,
            groups: view.groups.groups().to_vec(),
            settings: view.settings.clone(),
            disk: Disk::capture(root)?,
            bodies: Self::bodies(root)?,
            hosts: LoadedHosts::capture(scenario),
        })
    }

    fn bodies(root: &Path) -> TestResult<DocumentBytes> {
        ["a.md", "b.md", "c.md", "d.md"]
            .into_iter()
            .map(|name| {
                let path = root.join(name);
                let bytes = std::fs::read(&path)?;
                Ok((path, bytes))
            })
            .collect()
    }

    pub(super) fn unchanged(&self, scenario: &Scenario) -> TestResult {
        let owner = scenario.owner.borrow();
        let view = owner.view();
        assert_eq!(owner.tab_model_generation(), self.model);
        assert_eq!(view.binding_epoch?, self.binding);
        assert_eq!(view.documents, self.documents);
        assert_eq!(view.raw_active_index, self.active);
        assert_eq!(view.groups.groups(), self.groups);
        assert_eq!(view.settings, &self.settings);
        let root = scenario.path.parent().ok_or("fixture root missing")?;
        self.disk.unchanged(root)?;
        self.content_unchanged(scenario)
    }

    pub(super) fn content_unchanged(&self, scenario: &Scenario) -> TestResult {
        for (path, bytes) in &self.bodies {
            assert_eq!(&std::fs::read(path)?, bytes);
        }
        self.hosts.unchanged(scenario)
    }
}
