use super::TestResult;
use crate::root_runtime::{AdapterFailure, AppDomainError, IntoAppAdapterFailure};
use katana_language_editor_egui::{
    EguiTextCommandSurfaceEditorError as EditorError, HostProjectionBindingError as BindingError,
    HostProjectionProviderError as ProviderError,
};
use katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceScenarioError;
use kle_storybook_host::{HostError, WorkspaceProjectionError};

fn provider<P, F>(error: P) -> EditorError<P, F> {
    EditorError::Binding(BindingError::Provider(ProviderError::Provider(error)))
}

#[test]
fn workspace_provider_retain_and_frame_keep_original_value_unit() -> TestResult {
    let retain =
        WorkspaceProjectionError::retain_error(provider(WorkspaceProjectionError::OwnerBorrow));
    let frame =
        WorkspaceProjectionError::frame_error(provider(WorkspaceProjectionError::HostBorrow));
    let AppDomainError::WorkspaceAdapter(AdapterFailure::Retain(raw)) = retain else {
        return Err("retain".into());
    };
    assert!(matches!(
        raw.raw(),
        EditorError::Binding(BindingError::Provider(ProviderError::Provider(
            WorkspaceProjectionError::OwnerBorrow
        )))
    ));
    let AppDomainError::WorkspaceAdapter(AdapterFailure::Frame(raw)) = frame else {
        return Err("frame".into());
    };
    assert!(matches!(
        raw.raw(),
        EditorError::Binding(BindingError::Provider(ProviderError::Provider(
            WorkspaceProjectionError::HostBorrow
        )))
    ));
    Ok(())
}

#[test]
fn functional_provider_retain_and_frame_keep_original_value_unit() -> TestResult {
    let retain = HostError::retain_error(provider(HostError::MissingFinalSelection));
    let frame = HostError::frame_error(provider(HostError::StateBorrowConflict));
    let AppDomainError::FunctionalAdapter(AdapterFailure::Retain(raw)) = retain else {
        return Err("retain".into());
    };
    assert!(matches!(
        raw.raw(),
        EditorError::Binding(BindingError::Provider(ProviderError::Provider(
            HostError::MissingFinalSelection
        )))
    ));
    let AppDomainError::FunctionalAdapter(AdapterFailure::Frame(raw)) = frame else {
        return Err("frame".into());
    };
    assert!(matches!(
        raw.raw(),
        EditorError::Binding(BindingError::Provider(ProviderError::Provider(
            HostError::StateBorrowConflict
        )))
    ));
    Ok(())
}

#[test]
fn scenario_provider_retain_and_frame_keep_original_value_unit() -> TestResult {
    let retain = FullTextCommandSurfaceScenarioError::retain_error(provider(
        FullTextCommandSurfaceScenarioError::LeaseConsumed,
    ));
    let frame = FullTextCommandSurfaceScenarioError::frame_error(provider(
        FullTextCommandSurfaceScenarioError::RevisionExhausted,
    ));
    let AppDomainError::ScenarioAdapter(AdapterFailure::Retain(raw)) = retain else {
        return Err("retain".into());
    };
    assert!(matches!(
        raw.raw(),
        EditorError::Binding(BindingError::Provider(ProviderError::Provider(
            FullTextCommandSurfaceScenarioError::LeaseConsumed
        )))
    ));
    let AppDomainError::ScenarioAdapter(AdapterFailure::Frame(raw)) = frame else {
        return Err("frame".into());
    };
    assert!(matches!(
        raw.raw(),
        EditorError::Binding(BindingError::Provider(ProviderError::Provider(
            FullTextCommandSurfaceScenarioError::RevisionExhausted
        )))
    ));
    Ok(())
}
