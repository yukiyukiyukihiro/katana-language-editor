use super::interaction::interact;
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactory, KucUiSelectionAvailability,
    KucUiSelectionRestoreError,
};
use kle_storybook_host::{DocumentState, FunctionalEditorHost, LeaseProvider};

#[test]
fn retained_root_rejects_selection_from_another_document_identity() -> Result<(), String> {
    let (host_a, host_b, before_b) = hosts()?;
    let mut root = retained_root(&host_a)?;
    let context = egui::Context::default();
    let snapshot = focused_snapshot(&context, &mut root)?;
    reject_other_document(&mut root, &host_b, &before_b, &snapshot)?;
    restore_same_document_clone(&context, &mut root, &host_a, &snapshot)
}

fn hosts() -> Result<(FunctionalEditorHost, FunctionalEditorHost, DocumentState), String> {
    let host_a = FunctionalEditorHost::with_document("document body", false)
        .map_err(|error| error.to_string())?;
    let host_b = FunctionalEditorHost::with_document("document body", false)
        .map_err(|error| error.to_string())?;
    let before_b = host_b.state();
    Ok((host_a, host_b, before_b))
}

fn retained_root(host: &FunctionalEditorHost) -> Result<EguiTextCommandSurfaceHostRoot, String> {
    let mut provider = LeaseProvider::new(host.clone());
    let lease = provider
        .retain_lease()
        .map_err(|error| format!("retain lease: {error:?}"))?;
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .map_err(|error| error.to_string())
}

fn focused_snapshot(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> Result<katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot, String> {
    let frame = interact(context, root, true)?;
    let snapshot = frame
        .ui_selection_after_input()
        .snapshot()
        .ok_or_else(|| {
            format!(
                "selection unavailable: {:?}",
                frame.ui_selection_after_input().availability()
            )
        })?
        .clone();
    if frame.ui_selection_after_input().availability()
        != KucUiSelectionAvailability::FocusedEditable
    {
        return Err("pointer selection did not produce a focused editable snapshot".into());
    }
    Ok(snapshot)
}

fn reject_other_document(
    root: &mut EguiTextCommandSurfaceHostRoot,
    host_b: &FunctionalEditorHost,
    before_b: &DocumentState,
    snapshot: &katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot,
) -> Result<(), String> {
    let mut provider = LeaseProvider::new(host_b.clone());
    provider
        .retain_lease()
        .map_err(|error| format!("advance host B lease: {error:?}"))?;
    let lease = provider
        .synchronize_lease()
        .map_err(|error| format!("synchronize lease: {error:?}"))?;
    root.synchronize_with_lease(lease)
        .map_err(|error| error.to_string())?;
    if root.restore_ui_selection_once(&snapshot.restore_request())
        != Err(KucUiSelectionRestoreError::DifferentDocument)
    {
        return Err("different document identity was not rejected".into());
    }
    if host_b.state() != *before_b {
        return Err("rejected restore changed host B document state".into());
    }
    Ok(())
}

fn restore_same_document_clone(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    host_a: &FunctionalEditorHost,
    snapshot: &katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot,
) -> Result<(), String> {
    let mut provider = LeaseProvider::new(host_a.clone());
    provider
        .synchronize_lease()
        .map_err(|error| format!("advance host A lease: {error:?}"))?;
    let lease = provider
        .synchronize_lease()
        .map_err(|error| format!("synchronize lease: {error:?}"))?;
    root.synchronize_with_lease(lease)
        .map_err(|error| error.to_string())?;
    interact(context, root, false)?;
    root.restore_ui_selection_once(&snapshot.restore_request())
        .map_err(|error| format!("same-document clone restore failed: {error:?}"))
}
