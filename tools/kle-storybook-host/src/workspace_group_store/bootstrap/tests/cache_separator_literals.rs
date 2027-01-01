use super::super::source::cache_key;
use std::path::Path;

pub(super) struct CacheKeyCase {
    pub name: &'static str,
    pub root: &'static str,
    pub key: &'static str,
    pub fs_suffix: &'static str,
    pub cache_tail: &'static str,
}

/* WHY: callerの独立literalを保持し、検査対象helperで期待値や入力keyを生成しない。 */
pub(super) const CASES: &[CacheKeyCase] = &[
    CacheKeyCase {
        name: "forward",
        root: "C:/workspace/",
        key: "workspace_tabs:C:/workspace",
        fs_suffix: "/",
        cache_tail: "",
    },
    CacheKeyCase {
        name: "backslash",
        root: r"C:\workspace\",
        key: r"workspace_tabs:C:\workspace",
        fs_suffix: r"\",
        cache_tail: "",
    },
    CacheKeyCase {
        name: "repeated-forward",
        root: "/workspace//",
        key: "workspace_tabs:/workspace/",
        fs_suffix: "//",
        cache_tail: "/",
    },
    CacheKeyCase {
        name: "repeated-backslash",
        root: r"C:\workspace\\",
        key: r"workspace_tabs:C:\workspace\",
        fs_suffix: r"\\",
        cache_tail: r"\",
    },
    CacheKeyCase {
        name: "mixed-forward-backslash",
        root: r"/workspace/\",
        key: "workspace_tabs:/workspace/",
        fs_suffix: r"/\",
        cache_tail: "/",
    },
    CacheKeyCase {
        name: "mixed-backslash-forward",
        root: r"/workspace\/",
        key: r"workspace_tabs:/workspace\",
        fs_suffix: r"\/",
        cache_tail: r"\",
    },
    CacheKeyCase {
        name: "no-forward-suffix",
        root: "/workspace",
        key: "workspace_tabs:/workspace",
        fs_suffix: "",
        cache_tail: "",
    },
    CacheKeyCase {
        name: "no-backslash-suffix",
        root: r"C:\workspace",
        key: r"workspace_tabs:C:\workspace",
        fs_suffix: "",
        cache_tail: "",
    },
];

#[test]
fn d3_f1_cache_separator_literal_table_is_os_independent() {
    for case in CASES {
        assert_eq!(cache_key(Path::new(case.root)), case.key, "{}", case.name);
    }
}
