use super::super::model::{Forwarding, Host};
use super::{Intake, deferred::workspace, receipt::Stamp};
use crate::source_closure::consumer_artifact_intake::files::read_json;
use serde::Deserialize;

pub(in crate::source_closure::functional_frame_intake) const STAGES: [&str; 3] =
    ["drag-input", "transfer-applied", "transfer-settled"];
pub(in crate::source_closure::functional_frame_intake) const EFFECT: &str =
    "workspace-reorder-effect.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure::functional_frame_intake) struct TabReorderIndex {
    schema: String,
    input_origin: String,
    dimensions: (u32, u32),
}

impl TabReorderIndex {
    pub(in crate::source_closure::functional_frame_intake) const SCHEMA: &str =
        "kle.functional-tab-reorder-index.v1";
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReorderEffect {
    schema: String,
    operation: String,
    started_frame: u64,
    queued: Stamp,
    applied: Stamp,
    settled: Stamp,
    binding_epoch: u64,
    successful_session_writes: u64,
    workspace_before_sha256: String,
    workspace_after_sha256: String,
}

impl Intake<'_> {
    pub(in crate::source_closure::functional_frame_intake) fn validate_reorder(
        mut self,
        index: &TabReorderIndex,
    ) -> Result<(), String> {
        if index.schema != TabReorderIndex::SCHEMA
            || index.input_origin != "synthetic_raw_input"
            || index.dimensions.0 == 0
            || index.dimensions.1 == 0
        {
            return Err("invalid tab reorder functional stage index".into());
        }
        let [input, applied, settled] = STAGES;
        let input = self.read_frame(input, index.dimensions)?;
        let applied = self.read_frame(applied, index.dimensions)?;
        let settled = self.read_frame(settled, index.dimensions)?;
        validate_frames(&input, &applied, &settled)?;
        let Host::Text {
            path,
            binding_epoch,
            ..
        } = &applied.host.after
        else {
            return Err("same-position transfer must preserve the active text document".into());
        };
        let (before, after) = workspace::validate_reorder(self.root, path)?;
        let effect: ReorderEffect = read_json(self.root, EFFECT, "tab reorder effect")?;
        effect.validate(
            (&input, &applied, &settled),
            *binding_epoch,
            (&before, &after),
        )
    }
}

fn validate_frames(
    input: &Forwarding,
    applied: &Forwarding,
    settled: &Forwarding,
) -> Result<(), String> {
    if [
        &input.host.after,
        &applied.host.before,
        &applied.host.after,
        &settled.host.before,
        &settled.host.after,
    ]
    .into_iter()
    .any(|state| state != &input.host.before)
        || [input, applied, settled]
            .into_iter()
            .flat_map(|frame| &frame.pass_receipts)
            .any(|receipt| receipt.event_cardinality != 0)
        || input.pixel_hash == applied.pixel_hash
        || input.accessibility_snapshot_hash == applied.accessibility_snapshot_hash
        || applied.pixel_hash != settled.pixel_hash
        || applied.accessibility_snapshot_hash != settled.accessibility_snapshot_hash
    {
        return Err("tab reorder root, accessibility or document state transition differs".into());
    }
    Ok(())
}

impl ReorderEffect {
    fn validate(
        &self,
        (input, applied, settled): (&Forwarding, &Forwarding, &Forwarding),
        binding_epoch: u64,
        (before, after): (&str, &str),
    ) -> Result<(), String> {
        if self.schema != "kle.tab-reorder-effect-diagnostic.v1"
            || self.operation != "same_position_processed"
            || self.successful_session_writes != 1
            || self.binding_epoch != binding_epoch
            || self.workspace_before_sha256 != before
            || self.workspace_after_sha256 != after
            || self.started_frame.checked_add(1) != Some(self.queued.frame_number)
            || self.queued.frame_number.checked_add(1) != Some(self.applied.frame_number)
            || self.applied.frame_number.checked_add(1) != Some(self.settled.frame_number)
            || !self.queued.matches(input)
            || !self.applied.matches(applied)
            || !self.settled.matches(settled)
        {
            return Err(
                "tab reorder effect does not match the checked frames and workspace snapshots"
                    .into(),
            );
        }
        Ok(())
    }
}
