#![cfg(test)]

use super::TestResult;
use crate::{host::FunctionalEditorHost, projection::LeaseFactory};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use katana_ui_core::text_surface::{
    TextSurfaceScrollRequest, TextSurfaceScrollRequestAcknowledgement,
    TextSurfaceScrollRequestResult, TextSurfaceScrollRequestToken,
};
use std::{fs, path::PathBuf};
use tempfile::TempDir;

pub(super) struct HostFixture {
    pub(super) _directory: TempDir,
    pub(super) path: PathBuf,
    pub(super) file_before: Vec<u8>,
    pub(super) host: FunctionalEditorHost,
    pub(super) state_before: crate::host::DocumentState,
    pub(super) saved_revision_before: u64,
}

impl HostFixture {
    pub(super) fn new(read_only: bool, make_dirty: bool, line_count: usize) -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("rendered-gutter.md");
        fs::write(&path, document(line_count).as_bytes())?;
        let file_before = fs::read(&path)?;
        let host = FunctionalEditorHost::with_file(&path, read_only)?;
        prepare_host(&host, make_dirty)?;
        *host.effect_error_slot().borrow_mut() = Some("preserved notice".into());
        let state_before = host.state();
        let saved_revision_before = host.shared().borrow().saved_revision;
        Ok(Self {
            _directory: directory,
            path,
            file_before,
            host,
            state_before,
            saved_revision_before,
        })
    }
}

pub(super) fn document(line_count: usize) -> String {
    (1..=line_count)
        .map(|row| format!("rendered gutter row {row:03}\n"))
        .collect()
}

pub(super) fn prepare_host(host: &FunctionalEditorHost, make_dirty: bool) -> TestResult {
    if !make_dirty {
        return Ok(());
    }
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    let original = state.snapshot().clone();
    let text = format!("{}unsaved tail\n", original.text());
    let selection = ByteSelection::new(text.len(), text.len());
    state.apply_transaction(EditTransaction::new(&original, text, selection)?)?;
    Ok(())
}

pub(super) fn next_lease(
    host: &FunctionalEditorHost,
) -> TestResult<katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease>
{
    let revision = host.allocate_projection_revision()?;
    Ok(LeaseFactory::new(host).issue(revision)?)
}

pub(super) fn pending(host: &FunctionalEditorHost) -> TestResult<TextSurfaceScrollRequest> {
    host.shared()
        .borrow()
        .search_navigation
        .pending()
        .ok_or_else(|| "host has no pending gutter request".into())
}

pub(super) fn pending_optional(
    host: &FunctionalEditorHost,
) -> TestResult<Option<TextSurfaceScrollRequest>> {
    Ok(host.shared().borrow().search_navigation.pending())
}

impl FunctionalEditorHost {
    pub(crate) fn terminal_scroll_ack(
        &self,
        token: &TextSurfaceScrollRequestToken,
    ) -> TestResult<TextSurfaceScrollRequestAcknowledgement> {
        match self
            .shared()
            .borrow()
            .search_navigation
            .terminal
            .as_ref()
            .ok_or("host has no terminal scroll result")?
        {
            TextSurfaceScrollRequestResult::Acknowledged(ack) => {
                assert_eq!(&ack.token, token);
                Ok(ack.clone())
            }
            result => Err(format!("KUC returned non-ack terminal result: {result:?}").into()),
        }
    }
}
