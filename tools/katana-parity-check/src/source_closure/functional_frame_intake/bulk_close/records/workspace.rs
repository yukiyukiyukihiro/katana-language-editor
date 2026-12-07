use super::Case;
use serde::Deserialize;

const ORIGINAL_ORDER: [&str; 4] = ["document.md", "second.md", "third.md", "fourth.md"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tab {
    path: String,
    pinned: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Workspace {
    version: u64,
    tabs: Vec<Tab>,
    active_path: Option<String>,
    expanded_directories: Vec<String>,
    groups: Vec<serde_json::Value>,
}

impl Workspace {
    pub(super) fn path(&self, name: &str) -> Result<String, String> {
        let mut matches = self.tabs.iter().filter(|tab| basename(&tab.path) == name);
        match (matches.next(), matches.next()) {
            (Some(tab), None) => Ok(tab.path.clone()),
            _ => Err(format!("bulk-close tab identity is not unique: {name}")),
        }
    }

    pub(super) fn index(&self, path: &str) -> Result<usize, String> {
        self.tabs
            .iter()
            .position(|tab| tab.path == path)
            .ok_or_else(|| format!("bulk-close path is absent: {path}"))
    }
}

pub(super) fn expected(
    case: Case,
) -> (&'static str, Option<&'static str>, &'static [&'static str]) {
    match case {
        Case::Others => ("second.md", Some("second.md"), &["second.md"]),
        Case::All => ("second.md", None, &[]),
        Case::Right => (
            "second.md",
            Some("second.md"),
            &["document.md", "second.md"],
        ),
        Case::Left => ("third.md", Some("third.md"), &["third.md", "fourth.md"]),
    }
}

pub(super) fn check_workspace(
    before: &Workspace,
    after: &Workspace,
    case: Case,
) -> Result<(), String> {
    if before.version != 2
        || after.version != 2
        || !before.groups.is_empty()
        || !after.groups.is_empty()
        || before.tabs.iter().chain(&after.tabs).any(|tab| tab.pinned)
        || !same_absolute_parent(before)
    {
        return Err("bulk-close workspace snapshot violates the KLE contract".into());
    }
    let (before_name, after_name, remaining) = expected(case);
    check_original(before, before_name)?;
    let expected = remaining
        .iter()
        .map(|name| before.path(name))
        .collect::<Result<Vec<_>, _>>()?;
    let active = after_name.map(|name| before.path(name)).transpose()?;
    if !after.tabs.iter().map(|tab| &tab.path).eq(&expected)
        || active != after.active_path
        || sorted_dirs(&before.expanded_directories) != sorted_dirs(&after.expanded_directories)
    {
        return Err(
            "bulk-close remaining order or workspace identity differs from the diagnostic".into(),
        );
    }
    Ok(())
}

fn check_original(before: &Workspace, active: &str) -> Result<(), String> {
    if !before
        .tabs
        .iter()
        .map(|tab| basename(&tab.path))
        .eq(ORIGINAL_ORDER)
        || before.active_path.as_deref() != Some(before.path(active)?.as_str())
    {
        return Err("bulk-close original workspace order or active document differs".into());
    }
    Ok(())
}

fn basename(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn same_absolute_parent(workspace: &Workspace) -> bool {
    let mut paths = workspace.tabs.iter().map(|tab| tab.path.replace('\\', "/"));
    let Some(first) = paths.next() else {
        return false;
    };
    let Some(parent) = absolute_parent(&first) else {
        return false;
    };
    paths.all(|path| absolute_parent(&path) == Some(parent))
}

fn absolute_parent(path: &str) -> Option<&str> {
    let (parent, _) = path.rsplit_once('/')?;
    let drive = matches!(path.as_bytes(), [letter, b':', b'/', ..] if letter.is_ascii_alphabetic());
    (path.starts_with('/') || drive).then_some(parent)
}

fn sorted_dirs(dirs: &[String]) -> Vec<&str> {
    let mut result = dirs.iter().map(String::as_str).collect::<Vec<_>>();
    result.sort_unstable();
    result
}
