#[path = "search_state/invalid.rs"]
mod invalid;
#[path = "search_state/valid.rs"]
mod valid;

use super::{fixture, run};
use serde_json::{Value, json};
use std::{error::Error, fs, path::Path};

type TestResult = Result<(), Box<dyn Error>>;

fn state() -> Value {
    json!({"kind":"text", "path":"document.md", "text":"a語b", "selection_anchor":0,
        "selection_focus":0, "document_revision":1, "read_only":false, "dirty":false,
        "undo_len":0, "redo_len":0, "binding_epoch":1, "active_index":0,
        "search":{"visible":true,"query":"語","replacement":"","regex":false,
            "case_sensitive":false,"whole_word":false,"matches":[{"start":1,"end":4}],
            "active_index":0,"validation_error":null,"pending_scroll":null}})
}

fn write_frame(root: &Path, name: &str, f: impl FnOnce(&mut Value)) -> TestResult {
    let path = root.join(name);
    let mut value: Value = serde_json::from_slice(&fs::read(&path)?)?;
    f(&mut value);
    fs::write(path, value.to_string())?;
    Ok(())
}

fn install_state(root: &Path) -> TestResult {
    write_frame(root, "in.forwarding.json", |v| v["host"]["after"] = state())?;
    write_frame(root, "out.forwarding.json", |v| {
        v["host"]["before"] = state();
        v["host"]["after"] = state();
    })
}
