use katana_ui_core::molecule::{DiagnosticId, DiagnosticsListEvent};
use katana_ui_core::text_surface::{TextSurfaceScrollRequestToken, TextSurfaceScrollTarget};
use kle_storybook_host::{
    ActiveDocumentView, AppGroupStore, BootstrapClipboard, CallerOwnedDocuments,
    DocumentSelectionOutcome, TextAccessPolicy, WorkspaceAppOwner, WorkspaceBootstrap,
    WorkspaceBootstrapInput, WorkspaceSaveInput,
};
use serde_json::json;
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
};

use super::{TestResult, transport::RootDispatch};

#[path = "workspace/live_jump.rs"]
mod live_jump;

pub(super) struct WorkspaceDiagnosticTarget {
    owner: Rc<RefCell<WorkspaceAppOwner>>,
    file: PathBuf,
    line: usize,
}

impl WorkspaceDiagnosticTarget {
    fn pending_target(&self) -> TestResult<TextSurfaceScrollRequestToken> {
        let owner = self.owner.borrow();
        let request = owner
            .view()
            .search?
            .and_then(|search| search.pending_scroll)
            .ok_or("workspace did not project a pending logical row")?;
        assert_eq!(
            request.target,
            TextSurfaceScrollTarget::LogicalRow {
                logical_row: self.line
            }
        );
        Ok(request.token)
    }

    pub(super) fn new(workspace: &Path, file: PathBuf, line: usize) -> TestResult<Self> {
        let owner = boot_workspace(workspace)?;
        assert!(matches!(owner.view().active, ActiveDocumentView::None));
        Ok(Self {
            owner: Rc::new(RefCell::new(owner)),
            file,
            line,
        })
    }

    pub(super) fn dispatcher(&self, expected_id: DiagnosticId) -> RootDispatch {
        let owner = Rc::clone(&self.owner);
        let file = self.file.clone();
        let line = self.line;
        RootDispatch::with_diagnostics_handler(move |event| {
            let DiagnosticsListEvent::NavigateRequested { id } = event else {
                return Ok(());
            };
            if id != &expected_id {
                return Err("navigation requested for an unregistered diagnostic".into());
            }
            let selected = owner
                .borrow_mut()
                .select_document_and_jump(&file, line)
                .map_err(|error| error.to_string())?;
            selected.binding_epoch.map_err(|error| error.to_string())?;
            assert!(matches!(
                selected.outcome.outcome,
                DocumentSelectionOutcome::OpenedText
            ));
            Ok(())
        })
    }

    pub(super) fn assert_jump(&self, content: &str) -> TestResult {
        let owner = self.owner.borrow();
        let view = owner.view();
        let ActiveDocumentView::Text { path, state } = view.active else {
            return Err("diagnostic target did not open as text".into());
        };
        assert_eq!(path, self.file);
        assert_eq!(view.scroll_to_line, Some(self.line));
        assert_eq!(state.text, content);
        assert!(!state.dirty);
        assert_eq!(fs::read_to_string(&self.file)?, content);
        Ok(())
    }
}

fn boot_workspace(root: &Path) -> TestResult<WorkspaceAppOwner> {
    let settings = json!({"workspace": {
        "restore_session": false,
        "open_workspace_in_tabs": false,
        "last_workspace": null,
        "open_tabs": [],
        "active_tab_idx": null,
    }});
    let global = json!({
        "persisted":[], "histories":[], "open_workspace_tabs":[], "active_workspace":null,
    });
    let settings_path = root.join("settings.json");
    let global_path = root.join("global.json");
    fs::write(&settings_path, serde_json::to_vec(&settings)?)?;
    fs::write(&global_path, serde_json::to_vec(&global)?)?;
    let boot = WorkspaceBootstrap::restore(WorkspaceBootstrapInput {
        documents: CallerOwnedDocuments::try_from_complete_documents(settings, global)?,
        store: AppGroupStore::new(settings_path, global_path),
        workspace: WorkspaceSaveInput {
            root: Some(root.to_owned()),
            ..Default::default()
        },
        policy: TextAccessPolicy { read_only: false },
        persistent_snapshot: Vec::new(),
        clipboard: BootstrapClipboard::Disabled,
    })?;
    Ok(boot.owner)
}
