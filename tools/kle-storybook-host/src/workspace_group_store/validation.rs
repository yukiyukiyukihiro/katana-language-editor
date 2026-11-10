use super::DocumentAdmissionError;
use serde_json::Value;

pub(super) fn settings(value: &Value) -> Result<(), DocumentAdmissionError> {
    require(value.is_object(), "settings", "object")?;
    let workspace = field(value, "workspace", "settings.workspace")?;
    require(workspace.is_object(), "settings.workspace", "object")?;
    strings(
        field(workspace, "open_tabs", "settings.workspace.open_tabs")?,
        "settings.workspace.open_tabs",
    )?;
    let active = field(
        workspace,
        "active_tab_idx",
        "settings.workspace.active_tab_idx",
    )?;
    let valid = active.is_null()
        || active
            .as_u64()
            .and_then(|value| usize::try_from(value).ok())
            .is_some();
    require(valid, "settings.workspace.active_tab_idx", "usize or null")
}

pub(super) fn global(value: &Value) -> Result<(), DocumentAdmissionError> {
    require(value.is_object(), "global", "object")?;
    for (key, path) in [
        ("persisted", "global.persisted"),
        ("histories", "global.histories"),
        ("open_workspace_tabs", "global.open_workspace_tabs"),
    ] {
        strings(field(value, key, path)?, path)?;
    }
    let active = field(value, "active_workspace", "global.active_workspace")?;
    require(
        active.is_null() || active.is_string(),
        "global.active_workspace",
        "string or null",
    )
}

fn field<'a>(
    value: &'a Value,
    key: &str,
    path: &'static str,
) -> Result<&'a Value, DocumentAdmissionError> {
    value
        .get(key)
        .ok_or(DocumentAdmissionError::MissingExplicitField { path })
}

fn strings(value: &Value, path: &'static str) -> Result<(), DocumentAdmissionError> {
    require(
        value
            .as_array()
            .is_some_and(|values| values.iter().all(Value::is_string)),
        path,
        "array<string>",
    )
}

fn require(
    valid: bool,
    path: &'static str,
    expected: &'static str,
) -> Result<(), DocumentAdmissionError> {
    if valid {
        Ok(())
    } else {
        Err(DocumentAdmissionError::InvalidShape { path, expected })
    }
}
