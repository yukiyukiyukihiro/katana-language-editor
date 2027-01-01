use super::super::{CallerOwnedDocuments, DocumentAdmissionError};
use super::settings::Options;
use super::{BootstrapEffect, BootstrapEvent, WorkspaceBootstrapInput, WorkspaceBootstrapReport};
use crate::WorkspaceSaveReport;
use serde_json::{Map, Value};
use std::path::Path;

pub(super) fn register_and_save(
    input: &mut WorkspaceBootstrapInput,
    root: &Path,
    options: &Options,
    report: &mut WorkspaceBootstrapReport,
) -> Result<(), DocumentAdmissionError> {
    sync(
        &mut input.documents,
        root,
        input.workspace.temporary,
        options,
    )?;
    let mut saved = WorkspaceSaveReport::default();
    input.store.write_global(&input.documents, &mut saved);
    report.events.push(BootstrapEvent::RegistrationSave(saved));
    if !input.workspace.temporary {
        report.events.push(BootstrapEvent::Undelivered(
            BootstrapEffect::WorkspaceTabScroll(root.into()),
        ));
    }
    Ok(())
}

fn sync(
    documents: &mut CallerOwnedDocuments,
    root: &Path,
    temporary: bool,
    options: &Options,
) -> Result<(), DocumentAdmissionError> {
    let opening = Value::String(root.display().to_string());
    for key in ["persisted", "histories"] {
        let paths = array(&mut documents.global, key)?;
        paths.retain(|path| path != &opening);
        if !temporary {
            paths.push(opening.clone());
        }
    }
    let next = registered_tabs(documents, &opening, temporary, options)?;
    documents.global.insert("active_workspace".into(), next);
    update_last(documents, opening, temporary, options)
}

fn registered_tabs(
    documents: &mut CallerOwnedDocuments,
    opening: &Value,
    temporary: bool,
    options: &Options,
) -> Result<Value, DocumentAdmissionError> {
    let active = documents.global.get("active_workspace").cloned().ok_or(
        DocumentAdmissionError::MissingExplicitField {
            path: "global.active_workspace",
        },
    )?;
    let tabs = array(&mut documents.global, "open_workspace_tabs")?;
    let next = if temporary {
        tabs.retain(|path| path != opening);
        if &active == opening {
            tabs.first().cloned().unwrap_or(Value::Null)
        } else {
            active
        }
    } else {
        normal_tabs(tabs, &active, opening, options.open_workspace_in_tabs);
        opening.clone()
    };
    Ok(next)
}

fn normal_tabs(tabs: &mut Vec<Value>, active: &Value, opening: &Value, in_tabs: bool) {
    if tabs.contains(opening) {
        return;
    }
    if in_tabs || tabs.is_empty() {
        tabs.push(opening.clone());
        return;
    }
    let index = tabs.iter().position(|path| path == active).unwrap_or(0);
    tabs[index] = opening.clone();
}

fn update_last(
    documents: &mut CallerOwnedDocuments,
    opening: Value,
    temporary: bool,
    options: &Options,
) -> Result<(), DocumentAdmissionError> {
    let workspace = documents
        .settings
        .get_mut("workspace")
        .and_then(Value::as_object_mut)
        .ok_or(DocumentAdmissionError::InvalidShape {
            path: "settings.workspace",
            expected: "object",
        })?;
    if !temporary || options.last_workspace.as_deref() == opening.as_str() {
        /* WHY: normalのlast更新をglobal初回保存より先に行い、次回legacy復元のrootを一致させる。 */
        workspace.insert(
            "last_workspace".into(),
            if temporary { Value::Null } else { opening },
        );
    }
    Ok(())
}

fn array<'a>(
    global: &'a mut Map<String, Value>,
    key: &str,
) -> Result<&'a mut Vec<Value>, DocumentAdmissionError> {
    global
        .get_mut(key)
        .and_then(Value::as_array_mut)
        .ok_or(DocumentAdmissionError::InvalidShape {
            path: "global",
            expected: "validated workspace arrays",
        })
}
