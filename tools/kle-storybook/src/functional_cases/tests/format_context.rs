use super::TestResult;
use crate::functional_input::InputFailure;
use crate::host_types::StorybookHost;
use crate::host_types_runtime::host_workspace::diagnostics::{DiagnosticRecord, Disposition};
use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass, KucInteractionLocatorError,
};
use kle_storybook_host::{
    ActiveDocumentView, DocumentState, HostError, SelectionIntent, StorageError,
    WorkspaceEffectOutcome,
};
use std::{fs, path::PathBuf};

const ORIGINAL: &str = "# 見出し\n本文⭐️\n";
const FORMATTED: &str = "# 見出し\n\n本文⭐️\n";
const EXTERNAL: &str = "external revision\n";

struct Fixture {
    _directory: tempfile::TempDir,
    file: PathBuf,
    host: StorybookHost,
}

impl Fixture {
    fn new(name: &str, read_only: bool) -> Result<Self, Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let root = fs::canonicalize(directory.path())?;
        let file = root.join(name);
        fs::write(&file, ORIGINAL)?;
        let host = if read_only {
            StorybookHost::read_only_contract_workspace(&root)?
        } else {
            StorybookHost::functional_workspace(&root)?
        };
        if name != "document.md" {
            let workspace = host.workspace.as_ref().ok_or("workspace missing")?;
            workspace
                .owner
                .try_borrow_mut()?
                .select_document(&file, SelectionIntent::Foreground)?;
        }
        Ok(Self {
            _directory: directory,
            file,
            host,
        })
    }

    fn context(&mut self) -> Result<(), InputFailure> {
        self.host.input_context_open()
    }

    fn format(&mut self) -> Result<(), InputFailure> {
        self.host
            .input_click("format", KucInteractionActionClass::ContextMenuItem)
    }

    fn state(&self) -> Result<DocumentState, Box<dyn std::error::Error>> {
        let workspace = self.host.workspace.as_ref().ok_or("workspace missing")?;
        let owner = workspace.owner.try_borrow()?;
        let ActiveDocumentView::Text { path, state } = owner.view().active else {
            return Err("active text document missing".into());
        };
        assert_eq!(path, self.file);
        Ok(state)
    }
}

#[test]
fn real_context_format_saves_and_keeps_one_undo_entry() -> TestResult {
    let mut fixture = Fixture::new("document.md", false)?;
    fixture.host.input_focus_text()?;
    fixture.context()?;
    fixture.format()?;
    let saved = fixture.state()?;
    assert_eq!(saved.text, FORMATTED);
    assert_eq!((saved.undo_len, saved.redo_len), (1, 0));
    assert!(!saved.dirty);
    assert_eq!(fs::read_to_string(&fixture.file)?, FORMATTED);

    fixture.host.input_toolbar("undo")?;
    let undone = fixture.state()?;
    assert_eq!(undone.text, ORIGINAL);
    assert_eq!((undone.undo_len, undone.redo_len), (0, 1));
    fixture.host.input_toolbar("redo")?;
    assert_eq!(fixture.state()?.text, FORMATTED);
    assert_eq!(fs::read_to_string(&fixture.file)?, FORMATTED);
    Ok(())
}

#[test]
fn real_context_format_accepts_uppercase_markdown_extension() -> TestResult {
    let mut fixture = Fixture::new("notes.MARKDOWN", false)?;
    fixture.context()?;
    fixture.format()?;
    assert_eq!(fixture.state()?.text, FORMATTED);
    assert_eq!(fs::read_to_string(&fixture.file)?, FORMATTED);
    Ok(())
}

#[test]
fn real_context_format_is_absent_for_read_only_or_non_markdown_documents() -> TestResult {
    for (name, read_only) in [("document.md", true), ("notes.txt", false)] {
        let mut fixture = Fixture::new(name, read_only)?;
        let before = fixture.state()?;
        fixture.context()?;
        assert!(matches!(
            fixture.format(),
            Err(InputFailure::Locator(KucInteractionLocatorError::Missing))
        ));
        assert_eq!(fixture.state()?, before);
        assert_eq!(fs::read_to_string(&fixture.file)?, ORIGINAL);
    }
    Ok(())
}

#[test]
fn real_context_format_rejects_external_file_change_without_committing_history() -> TestResult {
    let mut fixture = Fixture::new("document.md", false)?;
    fixture.context()?;
    let before = fixture.state()?;
    fs::write(&fixture.file, EXTERNAL)?;
    fixture.format()?;
    assert_eq!(fixture.state()?, before);
    assert_eq!(fs::read_to_string(&fixture.file)?, EXTERNAL);
    let sample = fixture
        .host
        .diagnostics
        .latest_failure()
        .ok_or("missing Format failure")?;
    assert_eq!(sample.disposition, Disposition::KnownFailure);
    assert!(matches!(&sample.record, DiagnosticRecord::Effect {
        outcome: WorkspaceEffectOutcome::OperationRejected(HostError::Storage(
            StorageError::ExternalChange { path }
        )), ..
    } if path == &fixture.file));
    Ok(())
}
