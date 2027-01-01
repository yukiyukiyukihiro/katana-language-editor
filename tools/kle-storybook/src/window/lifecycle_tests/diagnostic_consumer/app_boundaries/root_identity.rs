use super::{TestResult, input};
use crate::host_types::StorybookProjectionProvider;
use crate::root_runtime::{RawDebugError, StorybookGenericRootForwarder};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceRootFactory,
};
use kle_storybook_host::{FunctionalEditorHost, LeaseProvider};

pub(super) fn standalone_host_identity() -> TestResult<String> {
    /* WHY: adapterのidentity誤コピーを検出するため、別hostのleaseをKUCへ直接渡す。 */
    let mut provider = LeaseProvider::new(FunctionalEditorHost::new()?);
    let lease = provider.retain_lease().map_err(RawDebugError::new)?;
    record_identity(lease)
}

fn foreign_scenario_identity() -> TestResult<String> {
    let mut provider = StorybookProjectionProvider::default();
    let lease = provider.retain_lease().map_err(RawDebugError::new)?;
    record_identity(lease)
}

fn record_identity(lease: EguiTextCommandSurfaceHostProjectionLease) -> TestResult<String> {
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .map_err(RawDebugError::new)?;
    let context = egui::Context::default();
    let mut result = None;
    let output = context.run_ui(input(), |ui| {
        result = Some(root.show(ui));
    });
    output.drop_without_applying_deltas();
    let frame = result
        .ok_or("identity oracle root not shown")?
        .map_err(RawDebugError::new)?;
    frame
        .forward_events_once(&mut StorybookGenericRootForwarder::default())
        .map_err(RawDebugError::new)?;
    Ok(frame.record().identity().to_owned())
}

#[test]
fn root_identity_contract_is_kuc_owned_and_target_specific_integration() -> TestResult {
    let expected = standalone_host_identity()?;
    assert_ne!(expected, foreign_scenario_identity()?);
    assert_eq!(expected, standalone_host_identity()?);
    Ok(())
}
