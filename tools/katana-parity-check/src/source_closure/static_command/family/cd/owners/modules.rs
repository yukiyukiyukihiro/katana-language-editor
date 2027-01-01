use super::super::{
    legacy::model::FixedAstSite,
    source::{self, Sources},
};

const LINKS: &[(&str, &str)] = &[
    (
        "crates/katana-ui/src/shell_ui/mod.rs",
        "mod shell_ui_update;",
    ),
    ("crates/katana-ui/src/app/mod.rs", "pub mod action;"),
    ("crates/katana-ui/src/app/mod.rs", "pub mod document;"),
    ("crates/katana-ui/src/app/mod.rs", "pub mod doc_close;"),
    ("crates/katana-ui/src/app/mod.rs", "pub mod workspace;"),
    (
        "crates/katana-ui/src/app/mod.rs",
        "pub(crate) use document_contract::DocumentOps;",
    ),
    (
        "crates/katana-ui/src/app/mod.rs",
        "pub(crate) use workspace::WorkspaceOps;",
    ),
    (
        "crates/katana-ui/src/app/mod.rs",
        "pub(crate) use action::ActionOps;",
    ),
    ("crates/katana-ui/src/app/action/mod.rs", "mod dispatch;"),
    (
        "crates/katana-ui/src/app/action/mod.rs",
        "mod dispatch_secondary;",
    ),
    ("crates/katana-ui/src/app/action/mod.rs", "mod file_open;"),
    (
        "crates/katana-ui/src/app/action/mod.rs",
        "mod process_document;",
    ),
    (
        "crates/katana-ui/src/app/action/mod.rs",
        "mod process_tabs;",
    ),
    (
        "crates/katana-ui/src/app/action/mod.rs",
        "pub(crate) use file_open::FileOpenOps;",
    ),
    ("crates/katana-ui/src/app/workspace/mod.rs", "mod open;"),
    ("crates/katana-ui/src/app/workspace/mod.rs", "mod poll;"),
    (
        "crates/katana-ui/src/app/workspace/mod.rs",
        "pub(crate) mod manage;",
    ),
    (
        "crates/katana-ui/src/app/workspace/open/mod.rs",
        "mod handlers;",
    ),
    (
        "crates/katana-ui/src/app/workspace/open/mod.rs",
        "mod session;",
    ),
    (
        "crates/katana-ui/src/app/workspace/open/mod.rs",
        "pub(crate) use handlers::WorkspaceOpenHandlersOps;",
    ),
];

pub(super) fn derive(sources: &impl Sources) -> Result<Vec<FixedAstSite>, String> {
    LINKS
        .iter()
        .map(|(path, expected)| {
            source::ast(sources, path)?.exact_item("family_module_graph", expected)
        })
        .collect()
}

pub(super) fn local_type(path: &str) -> Option<&'static str> {
    match path {
        "crates/katana-ui/src/app/action/file_open.rs" => Some("FileOpenOps"),
        "crates/katana-ui/src/app/workspace/open/handlers.rs" => Some("WorkspaceOpenHandlersOps"),
        "crates/katana-ui/src/app/workspace/open/session.rs" => Some("WorkspaceOpenSessionOps"),
        _ => None,
    }
}
