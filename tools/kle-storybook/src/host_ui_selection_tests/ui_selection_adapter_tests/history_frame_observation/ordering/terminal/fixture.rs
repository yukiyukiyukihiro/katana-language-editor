use super::*;
use katana_language_editor_egui::BoundInputSession;
use kle_storybook_host::WorkspaceEffectLog;
#[path = "fixture/bound.rs"]
mod bound;
pub(super) use bound::BoundFixture;
use std::path::PathBuf;

pub(super) struct Fixture {
    _directory: tempfile::TempDir,
    path: PathBuf,
    pub(super) host: FunctionalEditorHost,
    pub(super) editor: Box<Editor>,
    pub(super) context: egui::Context,
    pub(super) log: WorkspaceEffectLog,
    pub(super) selected: KucUiSelectionSnapshot,
}

impl Fixture {
    pub(super) fn forward_unbound(
        &mut self,
    ) -> TestResult<kle_storybook_host::ObservedStagedDocumentFrame> {
        let staging = self
            .editor
            .projection_provider()
            .begin_staged_document_frame()?;
        self.editor.synchronize_projection().map_err(debug_error)?;
        let frame = draw(
            &self.context,
            input(NEXT_TIME, same_frame_events(false)),
            "ab",
            |ui| self.editor.show_current_unforwarded(ui),
        )?;
        staging
            .forward_observed(
                &mut self.editor,
                frame,
                &mut StorybookGenericRootForwarder::default(),
                NEXT_TIME,
            )
            .map_err(|error| debug_error(error).into())
    }

    pub(super) fn seed_observed(&mut self) -> TestResult {
        let stage = self
            .editor
            .projection_provider()
            .begin_staged_document_frame()?;
        self.editor.synchronize_projection().map_err(debug_error)?;
        let frame = draw(
            &self.context,
            input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
            "a",
            |ui| self.editor.show_current_unforwarded(ui),
        )?;
        let observed = stage
            .forward_observed(
                &mut self.editor,
                frame,
                &mut StorybookGenericRootForwarder::default(),
                FIRST_TIME,
            )
            .map_err(debug_error)?;
        observed.complete_runtime(&mut self.editor)?;
        self.log.drain();
        Ok(())
    }

    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("terminal.md");
        std::fs::write(&path, SEED)?;
        let (host, provider) = workspace(directory.path(), &path)?;
        let mut editor = Box::new(Editor::new(provider).map_err(debug_error)?);
        let context = context();
        context.enable_accesskit();
        support::capture(&context, &mut editor)?;
        let selected = render_frame(
            &context,
            &mut editor,
            input(1.0, FunctionalRunState::select_all()),
        )
        .map_err(std::io::Error::other)?;
        let selected = committed_selection(&selected)?;
        assert_eq!(host.state().selection, ByteSelection::new(0, SEED.len()));
        let log = editor.projection_provider().effect_log()?;
        log.drain();
        Ok(Self {
            _directory: directory,
            path,
            host,
            editor,
            context,
            log,
            selected,
        })
    }

    pub(super) fn disk(&self) -> TestResult {
        assert_eq!(std::fs::read_to_string(&self.path)?, SEED);
        Ok(())
    }

    pub(super) fn bind(self) -> BoundFixture {
        let Self {
            _directory,
            path,
            host,
            editor,
            context,
            log,
            selected,
        } = self;
        let provider = editor.projection_provider().clone();
        BoundFixture {
            _directory,
            path,
            host,
            provider,
            session: Box::new(BoundInputSession::retained(*editor)),
            context,
            log,
            selected,
        }
    }
}

fn draw<T, E: std::fmt::Debug>(
    context: &egui::Context,
    mut raw: egui::RawInput,
    expected: &str,
    mut show: impl FnMut(&mut egui::Ui) -> Result<T, E>,
) -> TestResult<T> {
    support::set_viewport(&mut raw);
    let mut frames = Vec::new();
    let output = context.run_ui(raw, |ui| frames.push(show(ui)));
    assert_input(&output, expected)?;
    let completed = output.platform_output.num_completed_passes;
    output.drop_without_applying_deltas();
    crate::test_support_frame_results::finish(frames, completed)
        .map_err(|error| debug_error(error).into())
}

fn workspace(
    directory: &std::path::Path,
    path: &std::path::Path,
) -> TestResult<(FunctionalEditorHost, WorkspaceLeaseProvider)> {
    let mut coordinator = WorkspaceNavigationCoordinator::new();
    coordinator.select_filename(path, false)?;
    let host = coordinator.active_host().cloned().ok_or("no host")?;
    let owner = super::super::super::super::prepared_restore::workspace_owner_with_coordinator(
        directory,
        coordinator,
    )?;
    Ok((
        host,
        WorkspaceLeaseProvider::new(Rc::new(RefCell::new(owner))),
    ))
}

fn assert_input(output: &egui::FullOutput, expected: &str) -> TestResult {
    let accesskit = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AccessKit update")?;
    let values: Vec<_> = accesskit
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::accesskit::Role::MultilineTextInput)
        .filter_map(|(_, node)| node.value())
        .collect();
    assert_eq!(values, [expected]);
    Ok(())
}
