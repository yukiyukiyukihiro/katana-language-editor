#![cfg(test)]

use super::{Fixture, TestResult, Value};
use kle_storybook_host::{AppGroupStore, WorkspaceDocumentView};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

pub(super) fn saved_session(fixture: &Fixture) -> TestResult<Value> {
    Ok(serde_json::from_slice(&saved_session_bytes(fixture)?)?)
}

pub(super) fn saved_session_bytes(fixture: &Fixture) -> TestResult<Vec<u8>> {
    Ok(fs::read(saved_session_path(fixture)?)?)
}

pub(super) fn saved_session_path(fixture: &Fixture) -> TestResult<PathBuf> {
    let config = fixture.root.join(".kle-demo");
    let store = AppGroupStore::new(config.join("settings.json"), config.join("global.json"));
    Ok(store.workspace_state_path(&fixture.root)?)
}

pub(super) fn checked_saved_session_bytes(fixture: &Fixture) -> TestResult<Vec<u8>> {
    let bytes = saved_session_bytes(fixture)?;
    assert_session_matches_view(fixture, &bytes)?;
    Ok(bytes)
}

fn assert_session_matches_view(fixture: &Fixture, bytes: &[u8]) -> TestResult {
    let session: Value = serde_json::from_slice(bytes)?;
    let owner = fixture.owner.try_borrow()?;
    let view = owner.view();
    if session["tabs"] != Value::Array(persisted_tabs(&view.documents)) {
        return Err("persisted tabs differ from the workspace view".into());
    }

    let active_path = view
        .raw_active_index
        .and_then(|index| view.documents.get(index))
        .map(|document| document.path.display().to_string());
    let expected_active_path = serde_json::to_value(active_path)?;
    if session.get("active_path") != Some(&expected_active_path) {
        return Err("persisted active path differs from the workspace view".into());
    }
    if session["groups"] != serde_json::to_value(view.groups.groups())? {
        return Err("persisted groups differ from the workspace view".into());
    }
    Ok(())
}

fn persisted_tabs(documents: &[WorkspaceDocumentView]) -> Vec<Value> {
    documents
        .iter()
        .filter_map(|document| {
            let path = document.path.display().to_string();
            (!path.starts_with("Katana://"))
                .then(|| serde_json::json!({"path": path, "pinned": document.pinned}))
        })
        .collect()
}

#[cfg(test)]
#[path = "evidence_tests.rs"]
mod tests;

pub(super) enum Output {
    Temporary(tempfile::TempDir),
    Retained(PathBuf),
}

#[derive(Serialize)]
struct DeferredIndex<'a> {
    schema: &'static str,
    input_origin: &'static str,
    workspace_group_key: &'a str,
    input_stage: &'a str,
    applied_stage: &'a str,
    settled_stage: &'a str,
    dimensions: (u32, u32),
}

#[derive(Deserialize)]
struct FrameDimensions {
    width: u32,
    height: u32,
}

impl Output {
    pub(super) fn new() -> TestResult<Self> {
        Self::new_with("KLE_TAB_GROUP_EVIDENCE_DIR")
    }

    pub(super) fn new_with(environment: &str) -> TestResult<Self> {
        let Some(path) = std::env::var_os(environment).map(PathBuf::from) else {
            return Ok(Self::Temporary(tempfile::tempdir()?));
        };
        let parent = path.parent().ok_or("missing evidence parent")?;
        if !path.is_absolute() || parent.canonicalize()? != parent {
            return Err("evidence destination must have an absolute canonical parent".into());
        }
        fs::create_dir(&path)?;
        Ok(Self::Retained(path))
    }

    pub(super) fn path(&self) -> &Path {
        match self {
            Self::Temporary(directory) => directory.path(),
            Self::Retained(path) => path,
        }
    }

    pub(super) fn write_snapshots(&self, before: &[u8], after: &[u8]) -> TestResult {
        for (name, snapshot) in [
            ("workspace-before.json", before),
            ("workspace-after.json", after),
        ] {
            let file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(self.path().join(name))?;
            use std::io::Write as _;
            let mut file = file;
            file.write_all(snapshot)?;
        }
        Ok(())
    }

    pub(super) fn write_deferred_index(
        &self,
        workspace_group_key: &str,
        (input_stage, applied_stage, settled_stage): (&str, &str, &str),
        schema: &'static str,
    ) -> TestResult {
        let index = DeferredIndex {
            schema,
            input_origin: "synthetic_raw_input",
            workspace_group_key,
            input_stage,
            applied_stage,
            settled_stage,
            dimensions: self.frame_dimensions(input_stage)?,
        };
        self.write_index(&index)
    }

    pub(super) fn frame_dimensions(&self, input_stage: &str) -> TestResult<(u32, u32)> {
        let dimensions: FrameDimensions = serde_json::from_reader(fs::File::open(
            self.path().join(format!("{input_stage}.manifest.json")),
        )?)?;
        Ok((dimensions.width, dimensions.height))
    }

    pub(super) fn write_index(&self, index: &impl Serialize) -> TestResult {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.path().join("functional-stage-index.json"))?;
        serde_json::to_writer_pretty(file, index)?;
        Ok(())
    }
}

pub(super) fn assert_sequence(output: &Path, stages: &[&str]) -> TestResult {
    let receipts = stages
        .iter()
        .map(|stage| read_receipt(output, stage))
        .collect::<TestResult<Vec<_>>>()?;
    for pair in receipts.windows(2) {
        let [before, after] = pair else {
            return Err("missing paired receipts".into());
        };
        assert_eq!(before["root_identity"], after["root_identity"]);
        for field in ["frame_serial", "presentation_revision"] {
            let before = before[field]
                .as_u64()
                .ok_or("missing initial receipt sequence")?;
            let after = after[field]
                .as_u64()
                .ok_or("missing following receipt sequence")?;
            assert!(before < after, "receipt did not advance {field}");
        }
    }
    Ok(())
}

fn read_receipt(output: &Path, stage: &str) -> TestResult<Value> {
    let manifest: Value =
        serde_json::from_slice(&fs::read(output.join(format!("{stage}.forwarding.json")))?)?;
    let receipt = manifest["pass_receipts"]
        .get(0)
        .ok_or("missing root receipt")?;
    assert!(
        receipt["root_identity"]
            .as_str()
            .is_some_and(|id| !id.is_empty())
    );
    assert_eq!(receipt["consumed_once"], Value::Bool(true));
    Ok(receipt.clone())
}
