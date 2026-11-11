use super::*;
use crate::root_runtime::StorybookGenericRootForwarder;
use kle_storybook_host::{ActiveDocumentView, DocumentState, SelectionIntent};
use std::path::PathBuf;

const ORIGINAL: &str = "original 日本語⭐️";
type Editor = EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>;

pub(super) struct Fixture {
    _directory: tempfile::TempDir,
    path: PathBuf,
    owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub(super) provider: WorkspaceLeaseProvider,
    pub(super) editor: Box<Editor>,
    pub(super) context: egui::Context,
}

pub(super) fn error(value: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{value:?}"))
}

impl Fixture {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("staged.md");
        std::fs::write(&path, ORIGINAL)?;
        let mut owner = super::super::prepared_restore::workspace_owner(directory.path())?;
        owner.select_document(&path, SelectionIntent::Foreground)?;
        let owner = Rc::new(RefCell::new(owner));
        let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
        let editor = Box::new(Editor::new(provider.clone()).map_err(error)?);
        let mut fixture = Self {
            _directory: directory,
            path,
            owner,
            provider,
            editor,
            context: context(),
        };
        capture(&fixture.context, &mut fixture.editor)?;
        fixture.select_all()?;
        fixture.provider.effect_log()?.drain();
        Ok(fixture)
    }

    pub(super) fn state(&self) -> TestResult<DocumentState> {
        match self.owner.borrow().view().active {
            ActiveDocumentView::Text { state, .. } => Ok(state),
            actual => Err(format!("unexpected active view: {actual:?}").into()),
        }
    }

    pub(super) fn original_disk(&self) -> TestResult {
        assert_eq!(std::fs::read(&self.path)?, ORIGINAL.as_bytes());
        Ok(())
    }

    pub(super) fn select_all(&mut self) -> TestResult {
        let events = crate::functional_run::FunctionalRunState::select_all();
        self.render(events)?;
        assert_eq!(self.state()?.selection.range(), 0..self.state()?.text.len());
        Ok(())
    }

    pub(super) fn type_text(&mut self, text: &str) -> TestResult {
        assert!(self.render(vec![egui::Event::Text(text.into())])? > 0);
        Ok(())
    }

    fn render(&mut self, events: Vec<egui::Event>) -> TestResult<usize> {
        let mut input = egui::RawInput {
            events,
            ..Default::default()
        };
        support::set_viewport(&mut input);
        let mut passes = Vec::new();
        let output = self.context.run_ui(input, |ui| {
            passes.push(
                self.editor
                    .show_with_closed_frame(ui, &mut StorybookGenericRootForwarder::default()),
            );
        });
        output.drop_without_applying_deltas();
        assert_eq!(
            passes.len(),
            1,
            "staging scenario requires one actual committed pass"
        );
        let (frame, receipt) = passes.pop().ok_or("missing actual frame")?.map_err(error)?;
        assert!(receipt.consumed_once());
        assert!(frame.ui_selection_after_input().snapshot().is_some());
        Ok(receipt.event_cardinality())
    }
}
