use crate::{
    HostError, effects::HostEffectApplier, event_batch::EventBatch, host::FunctionalEditorHost,
};
use katana_language_editor::editing::ByteSelection;
use katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent::CommandActivated;
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

pub(super) struct FileFixture {
    _directory: TempDir,
    path: PathBuf,
}

impl FileFixture {
    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn new(contents: &str) -> Result<Self, Box<dyn Error>> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("document.md");
        fs::write(&path, contents)?;
        Ok(Self {
            _directory: directory,
            path,
        })
    }

    pub(super) fn host(&self, read_only: bool) -> Result<FunctionalEditorHost, Box<dyn Error>> {
        Ok(FunctionalEditorHost::with_file(&self.path, read_only)?)
    }

    pub(super) fn read(&self) -> Result<String, Box<dyn Error>> {
        Ok(fs::read_to_string(&self.path)?)
    }

    pub(super) fn write(&self, contents: &str) -> Result<(), Box<dyn Error>> {
        fs::write(&self.path, contents)?;
        Ok(())
    }
}

pub(super) fn selected_file_host(
    fixture: &FileFixture,
    read_only: bool,
) -> Result<FunctionalEditorHost, Box<dyn Error>> {
    let host = fixture.host(read_only)?;
    host.shared()
        .borrow_mut()
        .move_selection(ByteSelection::new(0, 4))?;
    Ok(host)
}

pub(super) fn apply(host: &FunctionalEditorHost, commands: Vec<&str>) -> Result<(), HostError> {
    let shared = host.shared();
    let (revision, projection) = {
        let state = shared.borrow();
        (
            state.snapshot().revision(),
            state.latest_projection_revision,
        )
    };
    HostEffectApplier::apply_batch(&shared, revision, projection, batch(commands))
}

fn batch(commands: Vec<&str>) -> EventBatch {
    let toolbar = commands
        .into_iter()
        .map(|action_id| CommandActivated {
            action_id: action_id.into(),
        })
        .collect();
    EventBatch {
        text: Vec::new(),
        toolbar,
        search: Vec::new(),
    }
}
