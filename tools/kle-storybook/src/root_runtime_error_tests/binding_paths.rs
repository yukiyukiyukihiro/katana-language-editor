use super::TestResult;
use crate::root_runtime::{
    AdapterFailure, AppDomainError, IntoAppAdapterFailure, StorybookForwardError,
};
use katana_language_editor_egui::kuc_root_binding::KucRootBindingFactoryError;
use katana_language_editor_egui::{
    EguiTextCommandSurfaceEditorError as EditorError, HostProjectionBindingError as BindingError,
    KucRootBindingError,
};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootFactoryError as FactoryError;
use kle_storybook_host::WorkspaceProjectionError;
use std::convert::Infallible;

#[test]
fn retain_factory_keeps_original_decode_value_unit() -> TestResult {
    let raw: EditorError<WorkspaceProjectionError, Infallible> =
        EditorError::Binding(BindingError::Retain(KucRootBindingFactoryError::Factory(
            FactoryError::Decode("original".into()),
        )));
    let domain = WorkspaceProjectionError::retain_error(raw);
    let AppDomainError::WorkspaceAdapter(AdapterFailure::Retain(raw)) = domain else {
        return Err("retain".into());
    };
    let EditorError::Binding(BindingError::Retain(KucRootBindingFactoryError::Factory(
        FactoryError::Decode(value),
    ))) = raw.raw()
    else {
        return Err("original factory".into());
    };
    assert_eq!(value, "original");
    Ok(())
}

#[test]
fn synchronize_and_render_remain_separate_variants_unit() -> TestResult {
    for synchronize in [false, true] {
        let factory = FactoryError::Root("original root".into());
        let frame = if synchronize {
            KucRootBindingError::Synchronize(factory)
        } else {
            KucRootBindingError::Render(factory)
        };
        let error =
            WorkspaceProjectionError::frame_error(EditorError::Binding(BindingError::Frame(frame)));
        assert_frame_variant(error, synchronize)?;
    }
    Ok(())
}

fn assert_frame_variant(error: AppDomainError, synchronize: bool) -> TestResult {
    let AppDomainError::WorkspaceAdapter(AdapterFailure::Frame(raw)) = error else {
        return Err("frame".into());
    };
    match raw.raw() {
        EditorError::Binding(BindingError::Frame(KucRootBindingError::Synchronize(
            FactoryError::Root(value),
        ))) => {
            assert!(synchronize);
            assert_eq!(value, "original root");
        }
        EditorError::Binding(BindingError::Frame(KucRootBindingError::Render(
            FactoryError::Root(value),
        ))) => {
            assert!(!synchronize);
            assert_eq!(value, "original root");
        }
        _ => return Err("unexpected binding frame variant".into()),
    }
    Ok(())
}

#[test]
fn dispatch_failure_remains_inside_forward_raw_value_unit() -> TestResult {
    use katana_ui_core::egui::text_command_surface::{
        EguiTextCommandSurfaceRootEventBatchDispatchError as DispatchError,
        EguiTextCommandSurfaceRootEventBatchForwardError as ForwardError,
    };
    let dispatch = StorybookForwardError::new(DispatchError::AlreadyConsumed);
    let raw = EditorError::Binding(BindingError::Frame(KucRootBindingError::Forward(
        ForwardError::Forwarder(dispatch),
    )));
    let domain = WorkspaceProjectionError::frame_error(raw);
    let AppDomainError::WorkspaceAdapter(AdapterFailure::Frame(raw)) = domain else {
        return Err("frame".into());
    };
    let EditorError::Binding(BindingError::Frame(KucRootBindingError::Forward(
        ForwardError::Forwarder(dispatch),
    ))) = raw.raw()
    else {
        return Err("dispatch".into());
    };
    assert!(matches!(dispatch.raw(), DispatchError::AlreadyConsumed));
    Ok(())
}
