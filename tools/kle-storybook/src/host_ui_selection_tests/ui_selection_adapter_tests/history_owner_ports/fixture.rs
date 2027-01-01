#![cfg(test)]

use super::*;
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;
use kle_storybook_host::{HistoryBinding, SelectionIntent};
use std::path::PathBuf;

const ORIGINAL: &str = "seed";
type Editor = EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>;
type WorkspaceSetup = (
    FunctionalEditorHost,
    WorkspaceLeaseProvider,
    Rc<RefCell<WorkspaceAppOwner>>,
);

pub(super) struct Fixture {
    _directory: tempfile::TempDir,
    path: PathBuf,
    pub(super) host: FunctionalEditorHost,
    pub(super) provider: WorkspaceLeaseProvider,
    pub(super) editor: Box<Editor>,
    pub(super) context: egui::Context,
    pub(super) binding: HistoryBinding,
    pub(super) initial_ui: KucUiSelectionSnapshot,
    pub(super) owner: Rc<RefCell<WorkspaceAppOwner>>,
}

pub(super) fn error(value: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{value:?}"))
}

impl Fixture {
    pub(super) fn new() -> TestResult<Self> {
        Self::build(false)
    }

    pub(super) fn new_with_neighbor() -> TestResult<Self> {
        Self::build(true)
    }

    fn build(with_neighbor: bool) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("owner.md");
        std::fs::write(&path, ORIGINAL)?;
        let neighbor = directory.path().join("neighbor.md");
        let (host, provider, owner) =
            workspace(directory.path(), &path, with_neighbor.then_some(&neighbor))?;
        let context = context();
        let mut editor = Box::new(Editor::new(provider.clone()).map_err(error)?);
        capture(&context, &mut editor)?;
        let selected = select_all(&context, &mut editor, &host)?;
        let binding = host.history_binding("91cb5aac-3403-4d00-9a56-699ad84ee2ab".parse()?);
        provider.effect_log()?.drain();
        Ok(Self {
            _directory: directory,
            path,
            host,
            provider,
            editor,
            context,
            binding,
            initial_ui: selected,
            owner,
        })
    }

    pub(super) fn input(&mut self, time: f64, events: Vec<egui::Event>) -> TestResult {
        super::render::input(self, time, events)
    }

    pub(super) fn original_disk(&self) -> TestResult {
        assert_eq!(std::fs::read(&self.path)?, ORIGINAL.as_bytes());
        Ok(())
    }

    pub(super) fn checked_retained_binding(&self) -> TestResult<HistoryBinding> {
        let unretained = self
            .provider
            .active_history_binding()?
            .ok_or("missing unretained history binding")?;
        let retained = self
            .editor
            .projection_provider()
            .active_history_binding()?
            .ok_or("missing active history binding")?;
        assert_eq!(retained.document, self.host.history_document_id());
        assert_ne!(retained.root, unretained.root);
        assert!(matches!(
            self.host.history_next_stable_observation_time(unretained),
            Err(HostError::History(
                kle_storybook_host::HistoryTransitionError::BindingMismatch
            ))
        ));
        self.host
            .history_next_stable_observation_time(retained)
            .map_err(error)?;
        Ok(retained)
    }
}

fn workspace(
    directory: &std::path::Path,
    path: &std::path::Path,
    neighbor: Option<&std::path::Path>,
) -> TestResult<WorkspaceSetup> {
    let mut coordinator = WorkspaceNavigationCoordinator::new();
    coordinator.select_filename(path, false)?;
    let host = coordinator
        .active_host()
        .cloned()
        .ok_or("active host missing")?;
    let mut owner =
        super::super::prepared_restore::workspace_owner_with_coordinator(directory, coordinator)?;
    if let Some(neighbor) = neighbor {
        std::fs::write(neighbor, "neighbor")?;
        owner.select_document(neighbor, SelectionIntent::Background)?;
        assert!(matches!(
            owner.view().active,
            kle_storybook_host::ActiveDocumentView::Text { ref path, .. }
                if path.file_name().is_some_and(|name| name == "owner.md")
        ));
    }
    let owner = Rc::new(RefCell::new(owner));
    let provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    Ok((host, provider, owner))
}

fn select_all(
    context: &egui::Context,
    editor: &mut Editor,
    host: &FunctionalEditorHost,
) -> TestResult<KucUiSelectionSnapshot> {
    let events = crate::functional_run::FunctionalRunState::select_all();
    let frame = render_frame(
        context,
        editor,
        egui::RawInput {
            events,
            ..Default::default()
        },
    )
    .map_err(error)?;
    assert_eq!(host.state().selection.range(), 0..ORIGINAL.len());
    frame
        .ui_selection_after_input()
        .snapshot()
        .cloned()
        .ok_or_else(|| "selected UI missing".into())
}
