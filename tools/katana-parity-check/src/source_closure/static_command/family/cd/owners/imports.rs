pub(super) fn expected(path: &str) -> Result<&'static [&'static str], String> {
    let path = path
        .strip_prefix("crates/katana-ui/src/")
        .ok_or("foreign source root")?;
    TABLE
        .iter()
        .find(|(key, _)| *key == path)
        .map(|(_, imports)| *imports)
        .ok_or_else(|| format!("unreviewed program import graph: {path}"))
}

const TABLE: &[(&str, &[&str])] = &[
    (
        "shell_ui/mod.rs",
        &[
            "use crate::app::*;",
            "use crate::app_state::AppAction;",
            "use eframe::egui;",
            "pub use types::ShellUiOps;",
            "use crate::shell::KatanaApp;",
        ],
    ),
    (
        "app/action/dispatch.rs",
        &[
            "use crate::app::*;",
            "use crate::app_state::*;",
            "use crate::shell::*;",
        ],
    ),
    (
        "app/action/dispatch_secondary.rs",
        &[
            "use crate::app::workspace::WorkspaceOps;",
            "use crate::app_state::*;",
            "use crate::shell::*;",
        ],
    ),
    (
        "app/action/file_open.rs",
        &[
            "use crate::app::DocumentOps;",
            "use crate::app::WorkspaceOps;",
            "use crate::app_state::{AppAction, StatusType};",
            "use crate::shell::KatanaApp;",
            "use std::path::{Path, PathBuf};",
        ],
    ),
    ("app/document.rs", DOCUMENT),
    (
        "app/action/process_document.rs",
        &[
            "use crate::app::*;",
            "use crate::shell::*;",
            "use std::path::PathBuf;",
        ],
    ),
    (
        "app/action/process_tabs.rs",
        &["use crate::app::*;", "use crate::shell::*;"],
    ),
    (
        "app/doc_close.rs",
        &["use crate::app::*;", "use crate::shell::*;"],
    ),
    ("app/workspace/mod.rs", WORKSPACE),
    (
        "app/workspace/open/handlers.rs",
        &[
            "use super::session::WorkspaceOpenSessionOps;",
            "use crate::app::DocumentOps;",
            "use crate::app::workspace::ExplorerLoadType;",
            "use crate::app::workspace::manage;",
            "use crate::shell::KatanaApp;",
        ],
    ),
    ("app/workspace/poll.rs", &["use super::*;"]),
    ("app/workspace/manage.rs", &["use super::*;"]),
    (
        "shell_ui/shell_ui_update.rs",
        &[
            "use crate::app::*;",
            "use crate::app_state::AppAction;",
            "use crate::shell::KatanaApp;",
            "use crate::shell_ui::ShellUiOps;",
            "use eframe::egui;",
            "use katana_platform::theme::Rgb;",
        ],
    ),
    (
        "app/action/mod.rs",
        &[
            "use crate::app::*;",
            "use crate::app_state::*;",
            "use crate::shell::*;",
            "pub(crate) use file_open::FileOpenOps;",
        ],
    ),
    (
        "app/workspace/open/session.rs",
        &[
            "use crate::app::image_document::ImageDocumentOps;",
            "use crate::app::preview::PreviewOps;",
            "use crate::app::workspace::WorkspaceTabSessionV2;",
            "use crate::app::workspace::manage;",
            "use crate::app::workspace::open::registration::WorkspaceRegistrationOps;",
            "use crate::shell::KatanaApp;",
        ],
    ),
];

const DOCUMENT: &[&str] = &[
    "use crate::app::*;",
    "use crate::shell::*;",
    "use crate::app::doc_close::DocCloseOps;",
    "use crate::app::doc_search::DocSearchRefresh;",
    "use crate::app::document_scroll::DocumentScrollOps;",
    "use crate::app::image_document::ImageDocumentOps;",
    "use crate::preview_pane::PreviewPane;",
    "use crate::shell_logic::ShellLogicOps;",
    "use katana_platform::FilesystemService;",
    "use crate::app_state::*;",
    "pub(crate) use super::document_contract::DocumentOps;",
];

const WORKSPACE: &[&str] = &[
    "use crate::app::*;",
    "use crate::shell::*;",
    "use katana_platform::CacheFacade;",
    "use crate::preview_pane::PreviewPane;",
    "use crate::shell_logic::ShellLogicOps;",
    "use katana_platform::FilesystemService;",
    "use crate::app_state::*;",
    "use std::ffi::OsStr;",
    "use std::sync::Arc;",
    "use std::sync::atomic::AtomicBool;",
    "use std::sync::mpsc::Receiver;",
];
