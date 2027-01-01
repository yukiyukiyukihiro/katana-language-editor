use crate::{FunctionalEditorHost, LeaseProvider};
use katana_language_editor_egui::host_projection_provider::HostProjectionBinding;
use katana_ui_core::egui::text_command_surface::{
    FileSelectionProjection, KucDialogControls, SelectionDialogProjection,
    SelectionDialogProjectionError, SelectionDialogProjectionLease,
};

fn dialog(revision: u64) -> Result<SelectionDialogProjectionLease, String> {
    let controls = KucDialogControls {
        cancel: "Cancel".into(),
        select: "Select".into(),
        search: "Search".into(),
        include: "Include".into(),
        exclude: "Exclude".into(),
        clear_history: "Clear history".into(),
        delete_history: "Delete history".into(),
        empty: "No results".into(),
    };
    SelectionDialogProjectionLease::new(
        revision,
        "File search",
        controls,
        SelectionDialogProjection::File(FileSelectionProjection {
            items: Vec::new(),
            failure: None,
        }),
    )
    .map_err(|error| format!("{error:?}"))
}

fn accepted(result: Result<bool, SelectionDialogProjectionError>) -> Result<(), String> {
    assert!(result.map_err(|error| format!("{error:?}"))?);
    Ok(())
}

fn rejected(result: Result<bool, SelectionDialogProjectionError>, received: u64) {
    assert!(matches!(
        result,
        Err(SelectionDialogProjectionError::StaleRevision {
            current: 2,
            received: actual,
        }) if actual == received
    ));
}

#[test]
fn editor_dialog_updates_do_not_reissue_or_mutate_the_document() -> Result<(), String> {
    let host = FunctionalEditorHost::new().map_err(|error| error.to_string())?;
    let mut provider = LeaseProvider::new(host.clone());
    let mut editor = provider.editor().map_err(|error| format!("{error:?}"))?;
    let before = host.state();
    let revision = host.shared().borrow().latest_projection_revision;
    accepted(editor.synchronize_selection_dialog(dialog(2)?))?;
    rejected(editor.synchronize_selection_dialog(dialog(2)?), 2);
    rejected(editor.synchronize_selection_dialog(dialog(1)?), 1);
    accepted(editor.synchronize_selection_dialog(dialog(3)?.open(false)))?;
    assert_eq!(host.state(), before);
    assert_eq!(host.shared().borrow().latest_projection_revision, revision);
    Ok(())
}

#[test]
fn provider_binding_preserves_dialog_revision_errors() -> Result<(), String> {
    let host = FunctionalEditorHost::new().map_err(|error| error.to_string())?;
    let mut binding = HostProjectionBinding::new(LeaseProvider::new(host.clone()))
        .map_err(|error| format!("{error:?}"))?;
    let before = host.state();
    let revision = host.shared().borrow().latest_projection_revision;
    accepted(binding.synchronize_selection_dialog(dialog(2)?))?;
    rejected(binding.synchronize_selection_dialog(dialog(1)?), 1);
    assert_eq!(host.state(), before);
    assert_eq!(host.shared().borrow().latest_projection_revision, revision);
    Ok(())
}

#[test]
fn root_binding_keeps_dialog_revision_separate_from_document_revision() -> Result<(), String> {
    let host = FunctionalEditorHost::new().map_err(|error| error.to_string())?;
    let mut binding = LeaseProvider::new(host.clone())
        .binding()
        .map_err(|error| error.to_string())?;
    let before = host.state();
    accepted(binding.synchronize_selection_dialog(dialog(2)?))?;
    rejected(binding.synchronize_selection_dialog(dialog(2)?), 2);
    rejected(binding.synchronize_selection_dialog(dialog(1)?), 1);
    assert_eq!(host.state(), before);
    Ok(())
}
