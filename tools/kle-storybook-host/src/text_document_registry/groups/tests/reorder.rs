#[path = "reorder_cases.rs"]
mod cases;
#[path = "reorder_groups.rs"]
mod groups;
#[path = "reorder_invalid.rs"]
mod invalid;
#[path = "reorder_kinds.rs"]
mod kinds;
#[path = "reorder_order.rs"]
mod order;
#[path = "reorder_paths.rs"]
mod paths;
#[path = "reorder_state.rs"]
mod state;
#[path = "reorder_state_branches.rs"]
mod state_branches;

use crate::text_document_registry::tests::{TestResult, edit, history, with_fs};
use crate::{
    TextDocumentRegistry, TextReorderError, TextReorderOutcome, TextTabGroup, TextTabGroups,
};
use std::path::{Path, PathBuf};

fn fixture(root: &Path) -> TestResult<(TextDocumentRegistry, Vec<PathBuf>)> {
    let (mut registry, paths) = super::close::open_four(root)?;
    disk(&paths)?;
    for (record, raw) in registry.records.iter_mut().zip(["A", "B", "C", "D"]) {
        record.raw_path = raw.into();
    }
    registry.active = Some(1);
    Ok((registry, paths))
}

fn value(id: &str, members: &[&str]) -> TextTabGroup {
    TextTabGroup {
        id: id.into(),
        name: match id {
            "g" => "G".into(),
            "h" => "H".into(),
            "demo" => "Demo".into(),
            _ => format!("name-{id}"),
        },
        color_hex: match id {
            "h" => "#445566",
            "demo" => "#808080",
            _ => "#112233",
        }
        .into(),
        collapsed: id == "h",
        members: members.iter().map(|member| (*member).into()).collect(),
    }
}

fn intent(value: Option<Option<&str>>) -> Option<Option<String>> {
    value.map(|target| target.map(str::to_owned))
}

fn disk(paths: &[PathBuf]) -> TestResult {
    for (path, expected) in paths.iter().zip([b"a", b"b", b"c", b"d"]) {
        assert!(path.is_file());
        assert_eq!(std::fs::read(path)?, expected);
    }
    Ok(())
}

fn layout(
    registry: &TextDocumentRegistry,
    saved: &[super::support::Saved],
    slots: &[usize],
    active: Option<usize>,
) -> TestResult {
    super::support::assert_layout(registry, saved, slots, active)
}
