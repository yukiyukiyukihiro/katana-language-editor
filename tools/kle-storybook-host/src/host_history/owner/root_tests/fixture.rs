#![cfg(test)]

use crate::{
    FunctionalEditorHost,
    host::{HostError, State},
    host_history::HistoryBinding,
    projection::LeaseFactory,
    search_navigation::rendered_root_tests::support::render::render,
    search_navigation::rendered_root_tests::support::transport::Dispatch,
};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
    EguiTextCommandSurfaceRootFactory,
};
use std::{error::Error, fs, path::PathBuf};
use tempfile::TempDir;
use uuid::Uuid;

pub(super) type TestResult<T = ()> = Result<T, Box<dyn Error>>;
pub(super) struct Fixture {
    _directory: TempDir,
    pub(super) path: PathBuf,
    pub(super) host: FunctionalEditorHost,
    pub(super) context: egui::Context,
    pub(super) root: Box<EguiTextCommandSurfaceHostRoot>,
}

impl Fixture {
    pub(super) fn observed_history() -> TestResult<Self> {
        let (directory, path, host) = create_host()?;
        let binding = host.history_binding(Uuid::new_v4());
        let context = egui::Context::default();
        let mut root = retained_root(&host)?;
        let mut dispatch = Dispatch;
        observe_history_snapshots(&host, binding, &context, &mut root, &mut dispatch)?;
        *host.effect_error_slot().borrow_mut() = Some("preserved notice".into());
        Ok(Self {
            _directory: directory,
            path,
            host,
            context,
            root: Box::new(root),
        })
    }

    pub(super) fn pending_candidate(&self) -> TestResult<State> {
        let mut candidate = self.host.shared().borrow().clone();
        assert!(matches!(
            candidate.undo(),
            Err(HostError::PendingHistoryRestore)
        ));
        assert!(candidate.pending_history_restore.is_some());
        Ok(candidate)
    }
}

pub(super) fn create_host() -> TestResult<(TempDir, PathBuf, FunctionalEditorHost)> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("history-owner.md");
    fs::write(&path, "seed body")?;
    let host = FunctionalEditorHost::with_file(&path, false)?;
    Ok((directory, path, host))
}

fn retained_root(host: &FunctionalEditorHost) -> TestResult<EguiTextCommandSurfaceHostRoot> {
    let projection_host = host.clone();
    let lease = LeaseFactory::new(&projection_host)
        .issue(projection_host.allocate_projection_revision()?)?;
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .map_err(|error| format!("retain KUC root: {error:?}").into())
}

fn observe_history_snapshots(
    host: &FunctionalEditorHost,
    binding: HistoryBinding,
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    dispatch: &mut Dispatch,
) -> TestResult {
    let seed_frame = focused_closed(host, context, root, dispatch)?;
    let seed_ui = seed_frame
        .ui_selection_after_input()
        .snapshot()
        .cloned()
        .ok_or("focused KUC selection snapshot missing")?;
    dispatch.forward(seed_frame)?;
    host.observe_history_before(1.0, binding, seed_ui)?;
    observe_changed_snapshot(host, binding, context, root, dispatch)
}

fn observe_changed_snapshot(
    host: &FunctionalEditorHost,
    binding: HistoryBinding,
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    dispatch: &mut Dispatch,
) -> TestResult {
    let seed = host.shared().borrow().snapshot().clone();
    let body = "changed body";
    let transaction =
        EditTransaction::new(&seed, body, ByteSelection::new(body.len(), body.len()))?;
    host.shared().borrow_mut().apply_transaction(transaction)?;
    synchronize_root(host, root)?;
    let changed_frame = focused_closed(host, context, root, dispatch)?;
    let changed_ui = changed_frame
        .ui_selection_after_input()
        .snapshot()
        .cloned()
        .ok_or("focused KUC selection snapshot missing")?;
    dispatch.forward(changed_frame)?;
    host.observe_history_before(2.0, binding, changed_ui)?;
    Ok(())
}

fn focused_closed(
    host: &FunctionalEditorHost,
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    dispatch: &mut Dispatch,
) -> TestResult<EguiTextCommandSurfaceHostRootFrame> {
    let (initial, _) = render(context, root, Vec::new())?;
    let mut continuation = initial
        .interaction_locator()
        .begin_text_selection()
        .map_err(|error| format!("text selection locator: {error:?}"))?;
    dispatch.forward(initial)?;
    synchronize_root(host, root)?;
    loop {
        let mut input = egui::RawInput::default();
        continuation
            .apply_to_raw_input_once(&mut input)
            .map_err(|error| format!("text selection input: {error:?}"))?;
        let (closed, _) = render(context, root, input.events)?;
        let Some(next) = continuation
            .advance(closed.interaction_locator())
            .map_err(|error| format!("text selection advance: {error:?}"))?
        else {
            return Ok(closed);
        };
        dispatch.forward(closed)?;
        synchronize_root(host, root)?;
        continuation = next;
    }
}

fn synchronize_root(
    host: &FunctionalEditorHost,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> TestResult {
    let lease = LeaseFactory::new(host).issue(host.allocate_projection_revision()?)?;
    root.synchronize_with_lease(lease)
        .map(|_| ())
        .map_err(|error| format!("synchronize KUC root: {error:?}").into())
}
