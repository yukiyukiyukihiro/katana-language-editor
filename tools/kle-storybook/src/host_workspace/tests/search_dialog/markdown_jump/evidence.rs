use super::{ObservedFrame, StorybookHost, TestResult, WorkspaceViewMode, selected_result_count};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{fs, path::PathBuf};

const INPUT: &str = "result-input";
const SETTLED: &str = "result-settled";

pub(super) struct Capture {
    directory: PathBuf,
    before: State,
    applied: Option<(Stage, (u32, u32))>,
}

#[derive(Serialize)]
struct State {
    mode: &'static str,
    dialog_open: bool,
    logical_row: Option<usize>,
    selection_deliveries: usize,
}

#[derive(Serialize)]
struct Stage {
    root_record_hash: String,
    state: State,
}

#[derive(Deserialize)]
struct FrameHeader {
    root_record_hash: String,
}

impl Capture {
    pub(super) fn start(
        host: &StorybookHost,
        initial: WorkspaceViewMode,
    ) -> TestResult<Option<Self>> {
        let Some(root) = std::env::var_os("KLE_WORKSPACE_MARKDOWN_JUMP_EVIDENCE_DIR") else {
            return Ok(None);
        };
        let directory = PathBuf::from(root).join(mode_name(initial));
        fs::create_dir(&directory)?;
        Ok(Some(Self {
            directory,
            before: State::read(host)?,
            applied: None,
        }))
    }

    pub(super) fn record_input(
        &mut self,
        host: &StorybookHost,
        frame: ObservedFrame<()>,
    ) -> TestResult {
        let dimensions = frame.dimensions();
        let receipt = frame.write_artifact(host, &self.directory, INPUT)?;
        assert_eq!(receipt.stage_id(), INPUT);
        self.applied = Some((self.stage(host, INPUT)?, dimensions));
        Ok(())
    }

    pub(super) fn finish(self, host: &StorybookHost, frame: ObservedFrame<()>) -> TestResult {
        let (applied, input_dimensions) = self
            .applied
            .as_ref()
            .ok_or("missing Markdown input stage")?;
        let settled_dimensions = frame.dimensions();
        let receipt = frame.write_artifact(host, &self.directory, SETTLED)?;
        assert_eq!(receipt.stage_id(), SETTLED);
        let effect = json!({
            "schema": "kle.workspace-markdown-jump-effect-diagnostic.v1",
            "before": self.before,
            "applied": applied,
            "settled": self.stage(host, SETTLED)?,
        });
        self.write_json("workspace-markdown-jump-effect.json", effect)?;
        self.write_index(*input_dimensions, settled_dimensions)
    }

    fn stage(&self, host: &StorybookHost, stage: &str) -> TestResult<Stage> {
        let path = self.directory.join(format!("{stage}.forwarding.json"));
        let header: FrameHeader = serde_json::from_slice(&fs::read(path)?)?;
        Ok(Stage {
            root_record_hash: header.root_record_hash,
            state: State::read(host)?,
        })
    }

    fn write_index(&self, input: (u32, u32), settled: (u32, u32)) -> TestResult {
        self.write_json(
            "functional-stage-index.json",
            json!({
                "schema": "kle.functional-workspace-markdown-jump-index.v1",
                "input_origin": "synthetic_raw_input",
                "input_dimensions": input,
                "settled_dimensions": settled,
            }),
        )
    }

    fn write_json(&self, name: &str, value: serde_json::Value) -> TestResult {
        fs::write(self.directory.join(name), serde_json::to_vec(&value)?)?;
        Ok(())
    }
}

impl State {
    fn read(host: &StorybookHost) -> TestResult<Self> {
        let owner = host
            .workspace
            .as_ref()
            .ok_or("workspace")?
            .owner
            .try_borrow()?;
        let view = owner.view();
        Ok(Self {
            mode: mode_name(view.view_mode),
            dialog_open: view.search_modal_open,
            logical_row: view.scroll_to_line,
            selection_deliveries: selected_result_count(host),
        })
    }
}

fn mode_name(mode: WorkspaceViewMode) -> &'static str {
    match mode {
        WorkspaceViewMode::CodeOnly => "code-only",
        WorkspaceViewMode::PreviewOnly => "preview-only",
        WorkspaceViewMode::Split => "split",
    }
}
