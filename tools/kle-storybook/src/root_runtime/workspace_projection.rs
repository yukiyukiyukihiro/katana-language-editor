use super::{
    AppDomainError, InjectedProjection, StorybookGenericRootForwarder, StorybookProjection,
    StorybookRootFrame, validate_interactive_evidence,
};
use katana_language_editor_egui::{KucRootBindingReceipt, UnforwardedKucFrame};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucInteractionLocator,
};
use kle_storybook_host::{StagedDocumentFrame, WorkspaceDialogLabels, WorkspaceLeaseProvider};
use std::path::Path;

pub(crate) struct WorkspaceProjection {
    inner: InjectedProjection<WorkspaceLeaseProvider>,
    provider: WorkspaceLeaseProvider,
    labels: WorkspaceDialogLabels,
    staged: Option<StagedDocumentFrame>,
    input_time: Option<f64>,
}

impl WorkspaceProjection {
    pub(crate) fn new(
        provider: WorkspaceLeaseProvider,
        labels: WorkspaceDialogLabels,
    ) -> Result<Self, AppDomainError> {
        let inner = InjectedProjection::new(provider.clone())?;
        Ok(Self {
            inner,
            provider,
            labels,
            staged: None,
            input_time: None,
        })
    }

    fn synchronize_dialog(&mut self) -> Result<(), AppDomainError> {
        let lease = self
            .provider
            .project_search_dialog(&self.labels)
            .map_err(AppDomainError::WorkspaceProjection)?;
        if let Some(lease) = lease {
            self.inner
                .editor
                .synchronize_selection_dialog(lease)
                .map_err(AppDomainError::SelectionDialog)?;
        }
        Ok(())
    }
}

impl StorybookProjection for WorkspaceProjection {
    fn prepare_unforwarded(&mut self) -> Result<(), AppDomainError> {
        self.staged = None;
        self.input_time = None;
        self.provider.reset_prepared_activity();
        self.synchronize_dialog()?;
        let editor_provider = self.inner.editor.projection_provider();
        let staged = editor_provider
            .begin_staged_document_frame()
            .map_err(AppDomainError::WorkspaceProjection)?;
        self.inner.prepare_unforwarded()?;
        if self
            .inner
            .editor
            .projection_provider()
            .active_history_binding()
            .map_err(AppDomainError::WorkspaceProjection)?
            .is_some()
        {
            self.staged = Some(staged);
        }
        Ok(())
    }

    fn prepared_activity(&self) -> bool {
        self.provider.prepared_activity()
    }

    fn show_current_unforwarded(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<UnforwardedKucFrame, AppDomainError> {
        self.input_time = Some(ui.input(|input| input.time));
        self.inner.show_current_unforwarded(ui)
    }

    fn forward_unforwarded(
        &mut self,
        frame: UnforwardedKucFrame,
    ) -> Result<(EguiTextCommandSurfaceHostRootFrame, KucRootBindingReceipt), AppDomainError> {
        let time = self.input_time.take();
        let Some(staged) = self.staged.take() else {
            return self.inner.forward_unforwarded(frame);
        };
        let time = time.ok_or(AppDomainError::MissingWorkspaceFrameTime)?;
        let mut forwarder = StorybookGenericRootForwarder::default();
        let observed = staged
            .forward_observed(&mut self.inner.editor, frame, &mut forwarder, time)
            .map_err(|error| {
                AppDomainError::WorkspaceHistory(Box::new(super::RawDebugError::new(error)))
            })?;
        validate_interactive_evidence(observed.receipt(), forwarder)?;
        observed
            .complete_runtime(&mut self.inner.editor)
            .map_err(|error| AppDomainError::WorkspaceHistory(Box::new(error)))
    }
    fn show_interactive_with_closed_frame(
        &mut self,
        ui: &mut egui::Ui,
        callback: &mut dyn FnMut(EguiTextCommandSurfaceHostRootFrame),
    ) -> Result<KucRootBindingReceipt, AppDomainError> {
        self.synchronize_dialog()?;
        self.inner.show_interactive_with_closed_frame(ui, callback)
    }

    fn show_write_artifact_and_forward_once(
        &mut self,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        callback: &mut dyn FnMut(&KucInteractionLocator),
    ) -> Result<StorybookRootFrame, AppDomainError> {
        self.synchronize_dialog()?;
        self.inner
            .show_write_artifact_and_forward_once(ui, output_dir, stage_id, callback)
    }
}
