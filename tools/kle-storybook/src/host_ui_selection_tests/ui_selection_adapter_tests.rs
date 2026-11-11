use katana_language_editor::HostProjectionProvider;
use katana_language_editor_egui::{
    EguiTextCommandSurfaceEditor, HostUiSelectionRestoreError, KucRootBinding,
};
use katana_ui_core::egui::text_command_surface::KucUiSelectionRestoreError;
use kle_storybook_host::{
    AppGroupStore, CallerOwnedDocuments, FunctionalEditorHost, LeaseProvider, TextAccessPolicy,
    TextTabGroups, WorkspaceAppOwner, WorkspaceLeaseProvider, WorkspaceNavigationCoordinator,
    WorkspaceOwnerContext, WorkspaceSaveInput,
};
use std::{cell::RefCell, error::Error, rc::Rc};

#[path = "ui_selection_adapter_tests/artifact_before_input.rs"]
mod artifact_before_input;
#[path = "ui_selection_adapter_tests/before_input.rs"]
mod before_input;
#[path = "ui_selection_adapter_tests/history_frame_observation.rs"]
mod history_frame_observation;
#[path = "ui_selection_adapter_tests/history_input_capture.rs"]
mod history_input_capture;
#[path = "ui_selection_adapter_tests/history_owner_ports.rs"]
mod history_owner_ports;
#[path = "ui_selection_adapter_tests/interaction.rs"]
mod interaction;
#[path = "ui_selection_adapter_tests/observed_history.rs"]
mod observed_history;
#[path = "ui_selection_adapter_tests/owned_restore.rs"]
mod owned_restore;
#[path = "ui_selection_adapter_tests/prepared_restore.rs"]
mod prepared_restore;
#[path = "ui_selection_adapter_tests/staged_document.rs"]
mod staged_document;
#[path = "ui_selection_adapter_tests/support.rs"]
mod support;
#[path = "ui_selection_adapter_tests/timed_host.rs"]
mod timed_host;
#[path = "ui_selection_adapter_tests/timeline.rs"]
mod timeline;
use support::{capture, context, render_frame};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[test]
fn focused_final_editor_frame_restores_once_and_fresh_request_succeeds() -> TestResult {
    let host = FunctionalEditorHost::with_document("selection target", false)?;
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    let context = context();
    let snapshot = capture(&context, &mut editor)?;
    assert_eq!(
        editor.ui_selection_before_input().phase(),
        katana_ui_core::egui::text_command_surface::KucUiSelectionPhase::BeforeInput
    );
    let request = snapshot.restore_request();
    editor
        .restore_ui_selection_once(&request)
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    assert!(matches!(
        editor.restore_ui_selection_once(&request),
        Err(HostUiSelectionRestoreError::Restore(
            KucUiSelectionRestoreError::DuplicateRequest
        ))
    ));
    editor
        .restore_ui_selection_once(&snapshot.restore_request())
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    Ok(())
}

#[test]
fn another_real_root_rejects_same_text_snapshot_without_document_mutation() -> TestResult {
    let host_a = FunctionalEditorHost::with_document("same text", false)?;
    let host_b = FunctionalEditorHost::with_document("same text", false)?;
    let context = context();
    let mut editor_a = LeaseProvider::new(host_a)
        .editor()
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    let snapshot = capture(&context, &mut editor_a)?;
    let mut editor_b = LeaseProvider::new(host_b.clone())
        .editor()
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    let before = host_b.state();
    assert!(matches!(
        editor_b.restore_ui_selection_once(&snapshot.restore_request()),
        Err(HostUiSelectionRestoreError::Restore(
            KucUiSelectionRestoreError::DifferentRoot
        ))
    ));
    assert_eq!(host_b.state(), before);
    Ok(())
}

#[test]
fn changed_host_document_rejects_snapshot_from_previous_projection() -> TestResult {
    let host = FunctionalEditorHost::with_document("before", false)?;
    let context = context();
    let mut editor = LeaseProvider::new(host.clone())
        .editor()
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    let snapshot = capture(&context, &mut editor)?;
    let before_operation = host.state();
    interaction::click_floating_action(&context, &mut editor, "heading1")?;
    let after_operation = host.state();
    assert_eq!(before_operation.text, "before");
    assert_eq!(after_operation.text, "# before");
    assert!(after_operation.revision > before_operation.revision);
    assert!(matches!(
        editor.restore_ui_selection_once(&snapshot.restore_request()),
        Err(HostUiSelectionRestoreError::Restore(
            KucUiSelectionRestoreError::DifferentDocument
        ))
    ));
    assert_eq!(host.state(), after_operation);
    Ok(())
}

#[test]
fn low_level_root_returns_different_root_before_first_show() -> TestResult {
    let host_a = FunctionalEditorHost::with_document("root A", false)?;
    let host_b = FunctionalEditorHost::with_document("root B", false)?;
    let context = context();
    let mut editor_a = LeaseProvider::new(host_a)
        .editor()
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    let snapshot = capture(&context, &mut editor_a)?;
    let mut provider = LeaseProvider::new(host_b);
    let lease = provider
        .retain_lease()
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let mut root =
        KucRootBinding::new(lease).map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    assert!(root.ui_selection_before_input().snapshot().is_none());
    assert_eq!(
        root.restore_ui_selection_once(&snapshot.restore_request()),
        Err(KucUiSelectionRestoreError::DifferentRoot)
    );
    Ok(())
}

#[test]
fn workspace_owner_borrow_fails_before_restore_and_preserves_host_state() -> TestResult {
    let fixture = support::workspace_fixture()?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let mut editor =
        EguiTextCommandSurfaceEditor::new(WorkspaceLeaseProvider::new(Rc::clone(&owner)))
            .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    let snapshot = capture(
        &context(),
        &mut LeaseProvider::new(fixture.host.clone())
            .editor()
            .map_err(|e| std::io::Error::other(format!("{e:?}")))?,
    )?;
    let before = fixture.host.state();
    let guard = owner.borrow_mut();
    /* WHY: 別rootのsnapshot検査より先にproviderの借用拒否が返ることを確認する。 */
    assert!(matches!(
        editor.restore_ui_selection_once(&snapshot.restore_request()),
        Err(HostUiSelectionRestoreError::Provider(
            katana_language_editor::HostProjectionProviderError::Provider(
                kle_storybook_host::WorkspaceProjectionError::OwnerBorrow
            )
        ))
    ));
    drop(guard);
    assert_eq!(fixture.host.state(), before);
    Ok(())
}

#[test]
fn unfocused_frame_has_no_reusable_snapshot() -> TestResult {
    let host = FunctionalEditorHost::with_document("focus", false)?;
    let mut editor = LeaseProvider::new(host)
        .editor()
        .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
    let frame = render_frame(&context(), &mut editor, egui::RawInput::default())
        .map_err(std::io::Error::other)?;
    assert_eq!(
        frame.ui_selection_after_input().availability(),
        katana_ui_core::egui::text_command_surface::KucUiSelectionAvailability::Unfocused
    );
    assert!(frame.ui_selection_after_input().snapshot().is_none());
    Ok(())
}
