pub(super) struct Case {
    pub(super) name: &'static str,
    pub(super) source: &'static str,
}

const INITIAL_DOCUMENT: &str =
    "# KLE Storybook\n\n日本語⭐️を編集してください。\n\n```rust\nfn main() {}\n```\n";

pub(super) const CASES: [Case; 3] = [
    Case {
        name: "initial-document",
        source: INITIAL_DOCUMENT,
    },
    Case {
        name: "blank-line-target",
        source: "A\n\nB",
    },
    Case {
        name: "blank-line-absent-control",
        source: "A\nB",
    },
];
