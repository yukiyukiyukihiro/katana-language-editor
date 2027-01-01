use std::collections::HashSet;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct WorkspaceTabEntry {
    pub(super) path: String,
    pub(super) pinned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct WorkspaceTabSessionV2 {
    pub(super) version: u32,
    pub(super) tabs: Vec<WorkspaceTabEntry>,
    pub(super) active_path: Option<String>,
    #[serde(default)]
    pub(super) expanded_directories: HashSet<String>,
    #[serde(default)]
    pub(super) groups: Vec<crate::TextTabGroup>,
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;
