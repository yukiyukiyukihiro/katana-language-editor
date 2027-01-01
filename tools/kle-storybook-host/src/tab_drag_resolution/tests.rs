#![cfg(test)]

use super::{TabDragReorder, TabDragResolveError as Error};
use crate::TextTabGroup;
use std::path::PathBuf;

mod cases;
mod invalid;

fn resolve(
    documents: &[PathBuf],
    groups: &[TextTabGroup],
    visible: &[usize],
    source: usize,
    boundary: usize,
    source_is_virtual: bool,
) -> Result<Option<TabDragReorder>, Error> {
    TabDragReorder::resolve(
        documents,
        groups,
        visible,
        source,
        boundary,
        source_is_virtual,
    )
}

fn paths(values: &[&str]) -> Vec<PathBuf> {
    values.iter().map(PathBuf::from).collect()
}

fn group(id: &str, members: &[&str]) -> TextTabGroup {
    TextTabGroup {
        id: id.into(),
        name: id.into(),
        color_hex: "#112233".into(),
        collapsed: false,
        members: members.iter().map(|member| (*member).into()).collect(),
    }
}

fn plan(from: usize, to: usize, group: Option<&str>) -> TabDragReorder {
    TabDragReorder {
        from,
        to,
        new_group_id: Some(group.map(str::to_owned)),
    }
}
