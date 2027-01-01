use kle_storybook_host::AppGroupStore;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

mod demo_seed_restart;
mod dirty_close_shortcut;
mod fixture;
mod non_destructive;
mod restore;
mod search_dialog;
mod search_startup;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

struct Fixture {
    directory: tempfile::TempDir,
    store: AppGroupStore,
    config: PathBuf,
}

fn settings(root: &Path, tabs: &[PathBuf]) -> Value {
    json!({ "workspace": { "restore_session": true, "open_workspace_in_tabs": true,
        "last_workspace": root, "open_tabs": tabs, "active_tab_idx": 0 },
        "opaque": { "keep": [2, "x"] }, "behavior": { "confirm_close_dirty_tab": true } })
}

fn global() -> Value {
    json!({ "persisted": [], "histories": [], "open_workspace_tabs": [],
        "active_workspace": null, "opaque": { "keep": "global" } })
}
