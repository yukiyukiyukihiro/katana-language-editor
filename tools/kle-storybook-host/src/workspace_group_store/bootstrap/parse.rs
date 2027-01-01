use super::super::wire::WorkspaceTabSessionV2;
use super::{BootstrapEvent, BootstrapParse, RestorePlan, WorkspaceBootstrapReport};
use crate::WorkspaceSaveInput;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Deserialize)]
struct Legacy {
    tabs: Vec<String>,
    active_idx: Option<usize>,
    #[serde(default)]
    expanded_directories: HashSet<String>,
}

pub(super) fn session(
    raw: &str,
    workspace: &mut WorkspaceSaveInput,
    report: &mut WorkspaceBootstrapReport,
) -> RestorePlan {
    let v2_error = match serde_json::from_str::<WorkspaceTabSessionV2>(raw) {
        Ok(v2) => {
            report
                .events
                .push(BootstrapEvent::Parse(BootstrapParse::V2));
            return v2_plan(v2, workspace);
        }
        Err(error) => error,
    };
    legacy(raw, workspace, report, v2_error)
}

fn legacy(
    raw: &str,
    workspace: &mut WorkspaceSaveInput,
    report: &mut WorkspaceBootstrapReport,
    v2_error: serde_json::Error,
) -> RestorePlan {
    match serde_json::from_str::<Legacy>(raw) {
        Ok(legacy) => {
            report
                .events
                .push(BootstrapEvent::Parse(BootstrapParse::Legacy));
            legacy_plan(legacy, workspace)
        }
        Err(legacy) => {
            report
                .events
                .push(BootstrapEvent::Parse(BootstrapParse::Invalid {
                    v2: v2_error,
                    legacy,
                }));
            RestorePlan::default()
        }
    }
}

fn legacy_plan(legacy: Legacy, workspace: &mut WorkspaceSaveInput) -> RestorePlan {
    workspace.expanded_directories = legacy
        .expanded_directories
        .into_iter()
        .map(Into::into)
        .collect();
    RestorePlan {
        tabs: legacy.tabs.into_iter().map(|p| (p.into(), false)).collect(),
        raw_active: legacy.active_idx,
        groups: Vec::new(),
    }
}

fn v2_plan(v2: WorkspaceTabSessionV2, workspace: &mut WorkspaceSaveInput) -> RestorePlan {
    let raw_active = v2
        .active_path
        .as_ref()
        .and_then(|active| v2.tabs.iter().position(|tab| &tab.path == active));
    workspace.expanded_directories = v2
        .expanded_directories
        .into_iter()
        .map(Into::into)
        .collect();
    RestorePlan {
        tabs: v2
            .tabs
            .into_iter()
            .map(|tab| (tab.path.into(), tab.pinned))
            .collect(),
        raw_active,
        groups: v2.groups,
    }
}
