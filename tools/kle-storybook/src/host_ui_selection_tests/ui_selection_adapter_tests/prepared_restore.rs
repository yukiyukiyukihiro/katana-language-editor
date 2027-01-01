use super::*;
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;
use kle_storybook_host::{ActiveDocumentView, SelectionIntent};
use serde_json::json;
use std::path::Path;

type Editor = EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>;
const INITIAL_TEXT: &str = "prepared日本語⭐️";

pub(super) struct Fixture {
    _directory: tempfile::TempDir,
    pub(super) owner: Rc<RefCell<WorkspaceAppOwner>>,
    pub(super) editor: Editor,
    pub(super) snapshot: KucUiSelectionSnapshot,
}

fn error(value: impl std::fmt::Debug) -> std::io::Error {
    std::io::Error::other(format!("{value:?}"))
}

impl Fixture {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("document.md");
        std::fs::write(&path, INITIAL_TEXT)?;
        let mut owner = workspace_owner(directory.path())?;
        owner.select_document(&path, SelectionIntent::Foreground)?;
        assert!(matches!(
            owner.view().active,
            ActiveDocumentView::Text { .. }
        ));
        let owner = Rc::new(RefCell::new(owner));
        let mut editor =
            EguiTextCommandSurfaceEditor::new(WorkspaceLeaseProvider::new(Rc::clone(&owner)))
                .map_err(error)?;
        let snapshot = capture(&context(), &mut editor)?;
        Ok(Self {
            _directory: directory,
            owner,
            editor,
            snapshot,
        })
    }

    fn state(&self) -> ActiveDocumentView {
        self.owner.borrow().view().active
    }
}

pub(super) fn workspace_owner(directory: &Path) -> TestResult<WorkspaceAppOwner> {
    workspace_owner_with_coordinator(directory, WorkspaceNavigationCoordinator::new())
}

pub(super) fn workspace_owner_with_coordinator(
    directory: &Path,
    coordinator: WorkspaceNavigationCoordinator,
) -> TestResult<WorkspaceAppOwner> {
    Ok(WorkspaceAppOwner::new(
        coordinator,
        WorkspaceOwnerContext {
            groups: TextTabGroups::new(Vec::new()),
            store: AppGroupStore::new(
                directory.join("settings.json"),
                directory.join("global.json"),
            ),
            documents: CallerOwnedDocuments::try_from_complete_documents(
                json!({"workspace":{"open_tabs":[],"active_tab_idx":null}}),
                json!({"persisted":[],"histories":[],"open_workspace_tabs":[],"active_workspace":null}),
            )?,
            workspace: WorkspaceSaveInput::default(),
            settings_save_error: None,
            policy: TextAccessPolicy { read_only: false },
        },
    ))
}

#[test]
fn prepared_restore_does_not_reborrow_the_real_workspace_owner() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.state();
    let request = fixture.snapshot.restore_request();
    let prepared = fixture
        .editor
        .prepare_ui_selection_restore()
        .map_err(error)?;
    let owner_borrow = fixture.owner.borrow_mut();
    prepared.restore_once(&request).map_err(error)?;
    drop(owner_borrow);
    assert_eq!(fixture.state(), before);
    assert_eq!(
        fixture.editor.ui_selection_before_input().snapshot(),
        Some(&fixture.snapshot)
    );
    Ok(())
}

#[test]
fn dropped_prepare_does_not_consume_request_and_duplicate_restore_is_rejected() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.state();
    let request = fixture.snapshot.restore_request();
    {
        let _abandoned = fixture
            .editor
            .prepare_ui_selection_restore()
            .map_err(error)?;
    }
    assert_eq!(fixture.state(), before);
    fixture
        .editor
        .prepare_ui_selection_restore()
        .map_err(error)?
        .restore_once(&request)
        .map_err(error)?;
    assert!(matches!(
        fixture
            .editor
            .prepare_ui_selection_restore()
            .map_err(error)?
            .restore_once(&request),
        Err(KucUiSelectionRestoreError::DuplicateRequest)
    ));
    assert_eq!(fixture.state(), before);
    Ok(())
}

#[test]
fn prepared_restore_rejects_another_root_without_consuming_its_request() -> TestResult {
    let mut fixture = Fixture::new()?;
    let other = FunctionalEditorHost::with_document(INITIAL_TEXT, false)?;
    let mut editor = LeaseProvider::new(other.clone()).editor().map_err(error)?;
    let snapshot = capture(&context(), &mut editor)?;
    let request = snapshot.restore_request();
    let before = fixture.state();
    assert!(matches!(
        fixture
            .editor
            .prepare_ui_selection_restore()
            .map_err(error)?
            .restore_once(&request),
        Err(KucUiSelectionRestoreError::DifferentRoot)
    ));
    assert_eq!(fixture.state(), before);
    editor
        .prepare_ui_selection_restore()
        .map_err(error)?
        .restore_once(&request)
        .map_err(error)?;
    Ok(())
}

#[test]
fn preparation_refuses_owner_borrow_before_touching_restore_request() -> TestResult {
    let mut fixture = Fixture::new()?;
    let before = fixture.state();
    let request = fixture.snapshot.restore_request();
    let borrowed = fixture.owner.borrow_mut();
    assert!(matches!(
        fixture.editor.prepare_ui_selection_restore(),
        Err(HostUiSelectionRestoreError::Provider(
            katana_language_editor::HostProjectionProviderError::Provider(
                kle_storybook_host::WorkspaceProjectionError::OwnerBorrow
            )
        ))
    ));
    drop(borrowed);
    fixture
        .editor
        .prepare_ui_selection_restore()
        .map_err(error)?
        .restore_once(&request)
        .map_err(error)?;
    assert_eq!(fixture.state(), before);
    Ok(())
}
