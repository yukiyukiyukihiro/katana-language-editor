use super::{BootstrapEvent, BootstrapSource, RestorePlan};
use super::{WorkspaceBootstrapInput, WorkspaceBootstrapReport, parse, settings::Options};
use crate::WorkspaceSaveReport;
use std::fs;
use std::path::Path;

const CACHE_PREFIX: &str = "workspace_tabs:";

pub(super) fn restore(
    input: &mut WorkspaceBootstrapInput,
    options: &Options,
    root: &Path,
    report: &mut WorkspaceBootstrapReport,
) -> RestorePlan {
    if !options.restore_session {
        report
            .events
            .push(BootstrapEvent::Source(BootstrapSource::Disabled));
        return RestorePlan::default();
    }
    if let Some(raw) = read_raw(input, root, report) {
        return parse::session(&raw, &mut input.workspace, report);
    }
    settings_plan(options, root, report)
}

fn settings_plan(
    options: &Options,
    root: &Path,
    report: &mut WorkspaceBootstrapReport,
) -> RestorePlan {
    let same = options.last_workspace.as_deref() == Some(root.to_string_lossy().as_ref());
    let source = if same {
        BootstrapSource::Settings
    } else {
        BootstrapSource::Empty
    };
    report.events.push(BootstrapEvent::Source(source));
    if same {
        RestorePlan {
            tabs: options
                .open_tabs
                .iter()
                .map(|path| (path.into(), false))
                .collect(),
            raw_active: options.active_tab_idx,
            groups: Vec::new(),
        }
    } else {
        RestorePlan::default()
    }
}

fn read_raw(
    input: &WorkspaceBootstrapInput,
    root: &Path,
    report: &mut WorkspaceBootstrapReport,
) -> Option<String> {
    if let Some(raw) = state_raw(input, root, report) {
        return Some(raw);
    }
    let key = cache_key(root);
    let raw = input
        .persistent_snapshot
        .iter()
        .find(|(candidate, _)| candidate == &key)
        .map(|(_, raw)| raw.clone());
    if let Some(raw) = &raw {
        report
            .events
            .push(BootstrapEvent::Source(BootstrapSource::Cache));
        let mut migration = WorkspaceSaveReport::default();
        /* WHY: 壊れたrawでもparse前に移行し、temporaryでも原典の試行を省略しない。 */
        input.store.write_session(root, raw, &mut migration);
        report
            .events
            .push(BootstrapEvent::CacheMigration(migration));
    }
    raw
}

fn state_raw(
    input: &WorkspaceBootstrapInput,
    root: &Path,
    report: &mut WorkspaceBootstrapReport,
) -> Option<String> {
    let path = match input.store.workspace_state_path(root) {
        Ok(path) => path,
        Err(error) => {
            report.events.push(BootstrapEvent::StateRead {
                path: input.store.settings_path.clone(),
                result: Err(error),
            });
            return None;
        }
    };
    read_path(&path, report)
}

fn read_path(path: &Path, report: &mut WorkspaceBootstrapReport) -> Option<String> {
    match fs::read_to_string(path) {
        Ok(raw) => {
            report.events.push(BootstrapEvent::StateRead {
                path: path.into(),
                result: Ok(()),
            });
            report
                .events
                .push(BootstrapEvent::Source(BootstrapSource::State));
            Some(raw)
        }
        Err(error) => {
            report.events.push(BootstrapEvent::StateRead {
                path: path.into(),
                result: Err(error),
            });
            None
        }
    }
}

pub(super) fn cache_key(root: &Path) -> String {
    let mut raw = root.to_string_lossy().into_owned();
    /* WHY: 原典はOSに関係なく両separatorを認識し、末尾一文字だけを除去する。 */
    if raw.ends_with('/') || raw.ends_with('\\') {
        let _ = raw.pop();
    }
    format!("{CACHE_PREFIX}{raw}")
}
