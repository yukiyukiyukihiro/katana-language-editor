use super::{expected::Expected, fixture::Fixture};
use crate::TextTabGroup;

pub(super) fn group(f: &Fixture, id: &str, names: &[&str]) -> TextTabGroup {
    let (name, color, collapsed) = match id {
        "g" => ("G", "#112233", false),
        "h" => ("H", "#445566", true),
        _ => ("E", "#778899", false),
    };
    TextTabGroup {
        id: id.into(),
        name: name.into(),
        color_hex: color.into(),
        collapsed,
        members: names
            .iter()
            .map(|name| f.raw(name).display().to_string())
            .collect(),
    }
}

pub(super) fn b0(f: &Fixture) -> Vec<TextTabGroup> {
    vec![
        group(f, "g", &["A", "B", "B", "X"]),
        group(f, "h", &["B", "C"]),
        group(f, "e", &[]),
    ]
}

pub(super) fn cleaned(f: &Fixture) -> Vec<TextTabGroup> {
    vec![group(f, "g", &["A", "B", "B"]), group(f, "h", &["B", "C"])]
}

pub(super) fn moved(f: &Fixture) -> Expected {
    Expected::new(
        f,
        &[("A", false), ("C", false), ("B", false)],
        Some(2),
        Some("B"),
        cleaned(f),
    )
}

pub(super) fn skipped(f: &Fixture) -> Expected {
    Expected::new(
        f,
        &[("A", false), ("B", false), ("C", false)],
        Some(1),
        Some("B"),
        cleaned(f),
    )
}

pub(super) fn same(f: &Fixture, grouped: bool, ghost_only: bool) -> Expected {
    let members = match (grouped, ghost_only) {
        (true, true) => vec!["B"],
        (true, false) => vec!["A", "B"],
        (false, _) => vec!["A"],
    };
    Expected::new(
        f,
        &[("A", false), ("B", false), ("C", false)],
        Some(1),
        Some("B"),
        vec![group(f, "g", &members), group(f, "h", &["C"])],
    )
}
