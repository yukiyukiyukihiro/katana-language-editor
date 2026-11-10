use super::validation;
use crate::text_document_registry::RegistryPersistentSnapshot;
use serde_json::{Map, Value};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DocumentAdmissionError {
    #[error("missing explicit field: {path}")]
    MissingExplicitField { path: &'static str },
    #[error("invalid document shape at {path}: expected {expected}")]
    InvalidShape {
        path: &'static str,
        expected: &'static str,
    },
}

/// 完全性・鮮度・排他所有はcallerが保証する。Valueだけでは検証できない。
/// 数値の保持保証は供給されたValue以降であり、raw JSONの任意精度保証ではない。
#[derive(Debug, Clone, PartialEq)]
pub struct CallerOwnedDocuments {
    pub(super) settings: Map<String, Value>,
    pub(super) global: Map<String, Value>,
}

impl CallerOwnedDocuments {
    pub fn try_from_complete_documents(
        settings: Value,
        global: Value,
    ) -> Result<Self, DocumentAdmissionError> {
        validation::settings(&settings)?;
        validation::global(&global)?;
        Ok(Self {
            settings: object(settings, "settings")?,
            global: object(global, "global")?,
        })
    }

    pub fn settings(&self) -> Value {
        Value::Object(self.settings.clone())
    }

    pub fn global(&self) -> Value {
        Value::Object(self.global.clone())
    }

    pub(super) fn update_tabs(
        &mut self,
        snapshot: &RegistryPersistentSnapshot,
    ) -> Result<(), DocumentAdmissionError> {
        let workspace = self
            .settings
            .get_mut("workspace")
            .and_then(Value::as_object_mut)
            .ok_or(DocumentAdmissionError::InvalidShape {
                path: "settings.workspace",
                expected: "object",
            })?;
        workspace.insert("open_tabs".into(), Value::Array(open_tabs(snapshot)));
        let active = match snapshot.raw_active_index {
            Some(index) => Value::from(index),
            None => Value::Null,
        };
        workspace.insert("active_tab_idx".into(), active);
        Ok(())
    }

    pub(super) fn activate_registered_workspace(&mut self, root: &str) -> bool {
        let registered = self
            .global
            .get("open_workspace_tabs")
            .and_then(Value::as_array)
            .is_some_and(|paths| paths.iter().any(|path| path.as_str() == Some(root)));
        if registered {
            self.global
                .insert("active_workspace".into(), Value::String(root.into()));
        }
        registered
    }
}

fn object(value: Value, path: &'static str) -> Result<Map<String, Value>, DocumentAdmissionError> {
    match value {
        Value::Object(map) => Ok(map),
        _ => Err(DocumentAdmissionError::InvalidShape {
            path,
            expected: "object",
        }),
    }
}

fn open_tabs(snapshot: &RegistryPersistentSnapshot) -> Vec<Value> {
    snapshot
        .documents
        .iter()
        .map(|document| document.raw_path.display().to_string())
        .filter(|path| !path.starts_with("Katana://"))
        .map(Value::String)
        .collect()
}
