use super::{FrameEvidence, INITIAL, KucInteractionLocator, KucRootBindingReceipt};
use super::{StorybookHost, StorybookRootError, TestResult, WorkspaceLifecycle};
use std::{fs::File, io::Write, path::PathBuf};

pub(super) struct AppCase {
    pub(super) directory: tempfile::TempDir,
    pub(super) host: StorybookHost,
    pub(super) context: egui::Context,
    pub(super) sink_probe: File,
    root_identity: String,
}

impl AppCase {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        std::fs::write(directory.path().join("document.md"), INITIAL)?;
        let workspace = WorkspaceLifecycle::demo(directory.path())?;
        let writer = File::create(directory.path().join("diagnostics.log"))?;
        let sink_probe = writer.try_clone()?;
        Self::with_diagnostic_writer(directory, workspace, Box::new(writer), sink_probe)
    }

    pub(super) fn with_diagnostic_writer(
        directory: tempfile::TempDir,
        workspace: WorkspaceLifecycle,
        writer: Box<dyn Write>,
        sink_probe: File,
    ) -> TestResult<Self> {
        let host = StorybookHost::with_workspace_and_diagnostic_writer(workspace, writer)?;
        let root_identity = super::root_identity::standalone_host_identity()?;
        let context = egui::Context::default();
        context.enable_accesskit();
        Ok(Self {
            directory,
            host,
            context,
            sink_probe,
            root_identity,
        })
    }

    pub(super) fn document(&self) -> PathBuf {
        self.directory.path().join("document.md")
    }

    pub(super) fn sink(&self) -> PathBuf {
        self.directory.path().join("diagnostics.log")
    }

    pub(super) fn expected_root_identity(&self) -> &str {
        &self.root_identity
    }

    pub(super) fn interactive(
        &mut self,
        raw: egui::RawInput,
    ) -> TestResult<(
        Result<KucRootBindingReceipt, StorybookRootError>,
        FrameEvidence,
    )> {
        let mut result = None;
        let mut output = self.context.run_ui(raw, |ui| {
            result = Some(
                self.host
                    .begin_workspace_update(ui.ctx())
                    .and_then(|()| self.host.show_interactive(ui)),
            );
        });
        output.textures_delta.clear();
        Ok((
            result.ok_or("interactive root not shown")?,
            FrameEvidence::take(output)?,
        ))
    }

    pub(super) fn successful(&mut self, raw: egui::RawInput) -> TestResult<FrameEvidence> {
        let (receipt, evidence) = self.interactive(raw)?;
        assert_receipt(&receipt?, &self.root_identity);
        Ok(evidence)
    }

    pub(super) fn artifact(
        &mut self,
        raw: egui::RawInput,
        callback: &mut dyn FnMut(&KucInteractionLocator) -> TestResult,
    ) -> TestResult<FrameEvidence> {
        let path = self.directory.path().join("artifacts");
        let mut result = None;
        let mut callback_result = None;
        let mut collect = |locator: &KucInteractionLocator| {
            callback_result = Some(callback(locator));
        };
        let output = self.context.run_ui(raw, |ui| {
            result = Some(self.host.show(ui, &path, "app-boundary", &mut collect));
        });
        let evidence = FrameEvidence::take(output)?;
        let frame = result.ok_or("artifact root not shown")??;
        assert_receipt(&frame.receipt, &self.root_identity);
        callback_result.ok_or("locator callback not reached")??;
        Ok(evidence)
    }
}

fn assert_receipt(receipt: &KucRootBindingReceipt, expected_root_identity: &str) {
    assert!(receipt.consumed_once());
    assert_eq!(receipt.root_identity(), expected_root_identity);
    assert!(!receipt.accessibility_snapshot_hash().is_empty());
}
