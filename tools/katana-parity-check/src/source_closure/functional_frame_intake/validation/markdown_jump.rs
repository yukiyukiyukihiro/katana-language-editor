use super::super::model::{Forwarding, Host, required_option};
use super::Intake;
use crate::source_closure::consumer_artifact_intake::files::read_json;
use serde::Deserialize;

pub(in crate::source_closure::functional_frame_intake) const STAGES: [&str; 2] =
    ["result-input", "result-settled"];
pub(in crate::source_closure::functional_frame_intake) const EFFECT: &str =
    "workspace-markdown-jump-effect.json";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::source_closure::functional_frame_intake) enum Case {
    PreviewFallback,
    ModePreserved,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure::functional_frame_intake) struct MarkdownJumpIndex {
    schema: String,
    input_origin: String,
    input_dimensions: (u32, u32),
    settled_dimensions: (u32, u32),
}

impl MarkdownJumpIndex {
    pub(in crate::source_closure::functional_frame_intake) const SCHEMA: &str =
        "kle.functional-workspace-markdown-jump-index.v1";

    fn validate(&self) -> Result<(), String> {
        if self.schema != Self::SCHEMA
            || self.input_origin != "synthetic_raw_input"
            || [self.input_dimensions, self.settled_dimensions]
                .iter()
                .any(|&(width, height)| width == 0 || height == 0)
        {
            return Err("invalid Markdown jump functional stage index".into());
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Effect {
    schema: String,
    before: State,
    applied: Stage,
    settled: Stage,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    root_record_hash: String,
    state: State,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    mode: Mode,
    dialog_open: bool,
    #[serde(deserialize_with = "required_option")]
    logical_row: Option<usize>,
    selection_deliveries: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Mode {
    CodeOnly,
    PreviewOnly,
    Split,
}

impl Intake<'_> {
    pub(in crate::source_closure::functional_frame_intake) fn validate_markdown_jump(
        mut self,
        index: &MarkdownJumpIndex,
    ) -> Result<Case, String> {
        index.validate()?;
        let [input, settled] = STAGES;
        let input = self.read_frame(input, index.input_dimensions)?;
        let settled = self.read_frame(settled, index.settled_dimensions)?;
        Self::validate_settled(&input, &settled)?;
        validate_input_frame(&input)?;
        let effect: Effect = read_json(self.root, EFFECT, "workspace Markdown jump effect")?;
        effect.validate(&input, &settled)
    }
}

fn validate_input_frame(input: &Forwarding) -> Result<(), String> {
    let mut events = input
        .pass_receipts
        .iter()
        .filter_map(|receipt| (receipt.event_cardinality > 0).then_some(receipt.event_cardinality));
    if !matches!(input.host.before, Host::Text { dirty: false, .. })
        || input.host.before != input.host.after
        || events.next() != Some(1)
        || events.next().is_some()
    {
        return Err(
            "Markdown jump input did not deliver one event with the document unchanged".into(),
        );
    }
    Ok(())
}

impl Effect {
    fn validate(&self, input: &Forwarding, settled: &Forwarding) -> Result<Case, String> {
        if self.schema != "kle.workspace-markdown-jump-effect-diagnostic.v1"
            || self.applied.root_record_hash != input.root_record_hash
            || self.settled.root_record_hash != settled.root_record_hash
            || input.accessibility_snapshot_hash == settled.accessibility_snapshot_hash
            || input.pixel_hash == settled.pixel_hash
        {
            return Err("Markdown jump effect does not match its recorded root frames".into());
        }
        validate_transition(&self.before, &self.applied.state, &self.settled.state)?;
        Ok(match self.before.mode {
            Mode::PreviewOnly => Case::PreviewFallback,
            Mode::CodeOnly | Mode::Split => Case::ModePreserved,
        })
    }
}

fn validate_transition(before: &State, applied: &State, settled: &State) -> Result<(), String> {
    let expected = match before.mode {
        Mode::PreviewOnly => Mode::CodeOnly,
        mode => mode,
    };
    if !before.dialog_open
        || before.logical_row.is_some()
        || applied.dialog_open
        || settled.dialog_open
        || applied.mode != expected
        || settled.mode != expected
        || applied.logical_row != Some(1)
        || settled.logical_row.is_some_and(|row| row != 1)
        || before.selection_deliveries.checked_add(1) != Some(applied.selection_deliveries)
        || applied.selection_deliveries != settled.selection_deliveries
    {
        return Err("Markdown jump did not close, target the requested row and apply the expected mode once".into());
    }
    Ok(())
}
