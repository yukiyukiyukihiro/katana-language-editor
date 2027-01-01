use super::{TextTabGroup, value};

type Members = &'static [(&'static str, &'static [&'static str])];
pub(super) struct Row {
    pub input: Option<Option<&'static str>>,
    pub model: Members,
    pub clean: Members,
}

pub(super) const ROWS: &[Row] = &[
    Row {
        input: None,
        model: &[
            ("g", &["A", "B", "B", "X"]),
            ("h", &["B", "C"]),
            ("demo", &["B"]),
        ],
        clean: &[
            ("g", &["A", "B", "B"]),
            ("h", &["B", "C"]),
            ("demo", &["B"]),
        ],
    },
    Row {
        input: Some(None),
        model: &[("g", &["A", "X"]), ("h", &["C"]), ("demo", &[])],
        clean: &[("g", &["A"]), ("h", &["C"])],
    },
    Row {
        input: Some(Some("g")),
        model: &[("g", &["A", "X", "B"]), ("h", &["C"]), ("demo", &[])],
        clean: &[("g", &["A", "B"]), ("h", &["C"])],
    },
    Row {
        input: Some(Some("missing")),
        model: &[("g", &["A", "X"]), ("h", &["C"]), ("demo", &[])],
        clean: &[("g", &["A"]), ("h", &["C"])],
    },
    Row {
        input: Some(Some("demo")),
        model: &[("g", &["A", "X"]), ("h", &["C"]), ("demo", &[])],
        clean: &[("g", &["A"]), ("h", &["C"])],
    },
];

pub(super) fn expected(rows: Members) -> Vec<TextTabGroup> {
    rows.iter()
        .map(|(id, members)| value(id, members))
        .collect()
}
