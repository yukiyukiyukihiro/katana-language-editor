use super::AdapterFailure;
use super::root_dispatch_evidence::StorybookDispatchEvidenceError;
use crate::host_types_runtime::{WorkspaceStartupError, WorkspaceUpdateError};
use katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceScenarioError;
use kle_storybook_host::{HostError, WorkspaceProjectionError};
use std::{error::Error, fmt};

#[derive(Debug)]
pub(crate) enum AppDomainError {
    RootPasses(Box<crate::test_support_frame_results::PassFailure<AppDomainError>>),
    WorkspaceAdapter(AdapterFailure<WorkspaceProjectionError>),
    FunctionalAdapter(AdapterFailure<HostError>),
    ScenarioAdapter(AdapterFailure<FullTextCommandSurfaceScenarioError>),
    FunctionalStartup(HostError),
    ScenarioStartup(FullTextCommandSurfaceScenarioError),
    WorkspaceStartup(WorkspaceStartupError),
    WorkspaceUpdate(WorkspaceUpdateError),
    WorkspaceProjection(WorkspaceProjectionError),
    WorkspaceHistory(Box<dyn Error + Send + Sync>),
    MissingWorkspaceFrameTime,
    SelectionDialog(katana_ui_core::egui::text_command_surface::SelectionDialogProjectionError),
    Evidence(StorybookEvidenceError),
}

#[derive(Debug)]
pub(crate) enum StorybookEvidenceError {
    Dispatch(StorybookDispatchEvidenceError),
    NotConsumed,
    DispatchMismatch,
    CardinalityExceeded,
}

impl fmt::Display for StorybookEvidenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dispatch(error) => fmt::Display::fmt(error, f),
            Self::NotConsumed => f.write_str("generic KUC root event batch was not consumed once"),
            Self::DispatchMismatch => {
                f.write_str("generic KUC dispatch receipt and Storybook record diverged")
            }
            Self::CardinalityExceeded => {
                f.write_str("generic KUC dispatch count exceeds the closed root event cardinality")
            }
        }
    }
}

impl Error for StorybookEvidenceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Dispatch(error) => Some(error),
            _ => None,
        }
    }
}

impl fmt::Display for AppDomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RootPasses(error) => fmt::Display::fmt(error, f),
            Self::WorkspaceAdapter(error) => fmt::Display::fmt(error, f),
            Self::FunctionalAdapter(error) => fmt::Display::fmt(error, f),
            Self::ScenarioAdapter(error) => fmt::Display::fmt(error, f),
            Self::FunctionalStartup(error) => fmt::Display::fmt(error, f),
            Self::ScenarioStartup(error) => fmt::Display::fmt(error, f),
            Self::WorkspaceStartup(error) => fmt::Display::fmt(error, f),
            Self::WorkspaceUpdate(error) => fmt::Display::fmt(error, f),
            Self::WorkspaceProjection(error) => fmt::Display::fmt(error, f),
            Self::WorkspaceHistory(error) => fmt::Display::fmt(error, f),
            Self::MissingWorkspaceFrameTime => f.write_str("workspace frame is missing input time"),
            Self::SelectionDialog(error) => fmt::Display::fmt(error, f),
            Self::Evidence(error) => fmt::Display::fmt(error, f),
        }
    }
}

impl Error for AppDomainError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(match self {
            Self::RootPasses(error) => error.as_ref(),
            Self::WorkspaceAdapter(error) => error,
            Self::FunctionalAdapter(error) => error,
            Self::ScenarioAdapter(error) => error,
            Self::FunctionalStartup(error) => error,
            Self::ScenarioStartup(error) => error,
            Self::WorkspaceStartup(error) => error,
            Self::WorkspaceUpdate(error) => error,
            Self::WorkspaceProjection(error) => error,
            Self::WorkspaceHistory(error) => error.as_ref(),
            Self::MissingWorkspaceFrameTime => return None,
            Self::SelectionDialog(error) => error,
            Self::Evidence(error) => error,
        })
    }
}
