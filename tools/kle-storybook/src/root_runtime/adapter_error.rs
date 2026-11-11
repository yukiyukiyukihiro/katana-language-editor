use super::{AppDomainError, RawDebugError};
use katana_language_editor_egui::{
    EguiTextCommandSurfaceEditorError as EditorError, HostProjectionBindingError,
    KucRootBindingError,
};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventBatchDispatchError, FullTextCommandSurfaceScenarioError,
};
use katana_ui_core::egui::{FullRootArtifactError, OpaqueRootArtifactReceiptError};
use kle_storybook_host::{HostError, WorkspaceProjectionError};
use std::{convert::Infallible, error::Error, fmt, io};

pub(crate) type StorybookForwardError =
    RawDebugError<EguiTextCommandSurfaceRootEventBatchDispatchError<Infallible>>;

#[derive(Debug)]
pub(crate) enum AdapterFailure<P> {
    Retain(RawDebugError<EditorError<P, Infallible>>),
    Frame(RawDebugError<EditorError<P, StorybookForwardError>>),
}

impl<P> AdapterFailure<P> {
    pub(crate) fn artifact_error(&self) -> Option<&OpaqueRootArtifactReceiptError> {
        match self {
            Self::Frame(error) => match error.raw() {
                EditorError::Binding(HostProjectionBindingError::Frame(
                    KucRootBindingError::Artifact(error),
                )) => Some(error),
                _ => None,
            },
            Self::Retain(_) => None,
        }
    }

    pub(crate) fn artifact_io(&self) -> Option<&io::Error> {
        match self.artifact_error()? {
            OpaqueRootArtifactReceiptError::Artifact(FullRootArtifactError::CreateDirectory(
                io,
            ))
            | OpaqueRootArtifactReceiptError::Artifact(FullRootArtifactError::Write {
                source: io,
                ..
            }) => Some(io),
            _ => None,
        }
    }

    fn artifact_cause(&self) -> Option<&(dyn Error + 'static)> {
        if let Some(io) = self.artifact_io() {
            return Some(io);
        }
        match self.artifact_error()? {
            OpaqueRootArtifactReceiptError::Artifact(FullRootArtifactError::Encode(error)) => {
                Some(error)
            }
            OpaqueRootArtifactReceiptError::Artifact(FullRootArtifactError::ManifestEncode(
                error,
            )) => Some(error),
            _ => None,
        }
    }
}

impl<P: fmt::Debug> fmt::Display for AdapterFailure<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Retain(raw) => write!(f, "KLE retain failed: {raw}"),
            Self::Frame(raw) => write!(f, "KLE frame failed: {raw}"),
        }
    }
}

impl<P: fmt::Debug + 'static> Error for AdapterFailure<P> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.artifact_cause().or(match self {
            Self::Retain(raw) => Some(raw as &(dyn Error + 'static)),
            Self::Frame(raw) => Some(raw as &(dyn Error + 'static)),
        })
    }
}

pub(crate) trait IntoAppAdapterFailure: fmt::Debug + Sized + 'static {
    fn retain_error(error: EditorError<Self, Infallible>) -> AppDomainError;
    fn frame_error(error: EditorError<Self, StorybookForwardError>) -> AppDomainError;
}

impl IntoAppAdapterFailure for WorkspaceProjectionError {
    fn retain_error(error: EditorError<Self, Infallible>) -> AppDomainError {
        AppDomainError::WorkspaceAdapter(AdapterFailure::Retain(RawDebugError::new(error)))
    }

    fn frame_error(error: EditorError<Self, StorybookForwardError>) -> AppDomainError {
        AppDomainError::WorkspaceAdapter(AdapterFailure::Frame(RawDebugError::new(error)))
    }
}

impl IntoAppAdapterFailure for HostError {
    fn retain_error(error: EditorError<Self, Infallible>) -> AppDomainError {
        AppDomainError::FunctionalAdapter(AdapterFailure::Retain(RawDebugError::new(error)))
    }

    fn frame_error(error: EditorError<Self, StorybookForwardError>) -> AppDomainError {
        AppDomainError::FunctionalAdapter(AdapterFailure::Frame(RawDebugError::new(error)))
    }
}

impl IntoAppAdapterFailure for FullTextCommandSurfaceScenarioError {
    fn retain_error(error: EditorError<Self, Infallible>) -> AppDomainError {
        AppDomainError::ScenarioAdapter(AdapterFailure::Retain(RawDebugError::new(error)))
    }

    fn frame_error(error: EditorError<Self, StorybookForwardError>) -> AppDomainError {
        AppDomainError::ScenarioAdapter(AdapterFailure::Frame(RawDebugError::new(error)))
    }
}
