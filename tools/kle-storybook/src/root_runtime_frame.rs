use super::{
    AppDomainError, IntoAppAdapterFailure, root_dispatch_evidence::StorybookDispatchEvidence,
};
use crate::host_types::StorybookRootFrame;
use katana_language_editor_egui::{
    EguiTextCommandSurfaceEditorError, HostProjectionBindingError, KucRootBindingError,
    KucRootBindingReceipt, StageUnforwardedInput, UnforwardedKucFrame,
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, FullTextCommandSurfaceScenarioError,
    KucUiSelectionObservation,
};
use katana_ui_core::egui::{OpaqueRootArtifactReceipt, OpaqueRootArtifactReceiptError};
use kle_storybook_host::{
    HistoryInputDocument, HostError, LeaseProvider, WorkspaceLeaseProvider,
    WorkspaceProjectionError,
};
use std::path::Path;

pub(crate) enum RootPass {
    Standalone(StageUnforwardedInput<LeaseProvider>),
    Workspace(StageUnforwardedInput<WorkspaceLeaseProvider>),
    Scenario(UnforwardedKucFrame),
}

pub(crate) struct FinishedRoot {
    pub(crate) before: KucUiSelectionObservation,
    pub(crate) closed: EguiTextCommandSurfaceHostRootFrame,
    pub(crate) receipt: KucRootBindingReceipt,
    pub(crate) dispatch: StorybookDispatchEvidence,
    pub(crate) input: Option<HistoryInputDocument>,
}

impl RootPass {
    pub(crate) fn write_artifact(
        &self,
        path: &Path,
        stage: &str,
    ) -> Result<OpaqueRootArtifactReceipt, AppDomainError> {
        match self {
            Self::Standalone(pass) => pass
                .write_artifact(path, stage)
                .map_err(artifact_error::<HostError>),
            Self::Workspace(pass) => pass
                .write_artifact(path, stage)
                .map_err(artifact_error::<WorkspaceProjectionError>),
            Self::Scenario(pass) => pass
                .write_artifact(path, stage)
                .map_err(artifact_error::<FullTextCommandSurfaceScenarioError>),
        }
    }
}

impl FinishedRoot {
    pub(crate) fn with_artifact(
        self,
        artifact_receipt: OpaqueRootArtifactReceipt,
    ) -> StorybookRootFrame {
        StorybookRootFrame {
            artifact_receipt,
            receipt: self.receipt,
            dispatch_receipt: *self.dispatch.dispatch_receipt(),
            class_dispatch_records: self.dispatch.class_dispatch_records().to_vec(),
        }
    }
}

fn artifact_error<P: IntoAppAdapterFailure>(
    error: OpaqueRootArtifactReceiptError,
) -> AppDomainError {
    P::frame_error(EguiTextCommandSurfaceEditorError::Binding(
        HostProjectionBindingError::Frame(KucRootBindingError::Artifact(error)),
    ))
}
