use super::super::{CallerOwnedDocuments, DocumentAdmissionError};
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Options {
    pub restore_session: bool,
    pub open_workspace_in_tabs: bool,
    pub last_workspace: Option<String>,
    pub open_tabs: Vec<String>,
    pub active_tab_idx: Option<usize>,
}

pub(super) fn read(documents: &CallerOwnedDocuments) -> Result<Options, DocumentAdmissionError> {
    let workspace = documents.settings.get("workspace").ok_or(
        DocumentAdmissionError::MissingExplicitField {
            path: "settings.workspace",
        },
    )?;
    for key in [
        "restore_session",
        "open_workspace_in_tabs",
        "last_workspace",
    ] {
        if workspace.get(key).is_none() {
            return Err(DocumentAdmissionError::MissingExplicitField {
                path: field_path(key),
            });
        }
    }
    serde_json::from_value(workspace.clone()).map_err(|_| DocumentAdmissionError::InvalidShape {
        path: "settings.workspace",
        expected: "explicit bootstrap settings",
    })
}

fn field_path(key: &str) -> &'static str {
    match key {
        "restore_session" => "settings.workspace.restore_session",
        "open_workspace_in_tabs" => "settings.workspace.open_workspace_in_tabs",
        _ => "settings.workspace.last_workspace",
    }
}
