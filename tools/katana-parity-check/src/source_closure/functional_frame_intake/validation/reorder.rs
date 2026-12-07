use super::super::model::{Forwarding, Host};
use super::{Intake, deferred::workspace, receipt::Stamp};
use crate::source_closure::consumer_artifact_intake::files::read_json;
use serde::Deserialize;

mod position;

pub(in crate::source_closure::functional_frame_intake) const EFFECT: &str =
    "workspace-reorder-effect.json";
const REORDER_STAGE_COUNT: usize = 3;

#[derive(Clone, Copy)]
pub(in crate::source_closure::functional_frame_intake) enum ReorderCase {
    Transfer,
    Ungroup,
    Position,
}

impl ReorderCase {
    pub(in crate::source_closure::functional_frame_intake) fn stages(
        self,
    ) -> [&'static str; REORDER_STAGE_COUNT] {
        match self {
            Self::Transfer => ["drag-input", "transfer-applied", "transfer-settled"],
            Self::Ungroup => ["drag-input", "ungroup-applied", "ungroup-settled"],
            Self::Position => ["drag-input", "reorder-applied", "reorder-settled"],
        }
    }

    fn expected_operation(self) -> &'static str {
        match self {
            Self::Position => "move_processed",
            Self::Transfer | Self::Ungroup => "same_position_processed",
        }
    }
}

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
    pub(in crate::source_closure::functional_frame_intake) const UNGROUP_SCHEMA: &str =
        "kle.functional-tab-ungroup-index.v1";
    pub(in crate::source_closure::functional_frame_intake) const POSITION_SCHEMA: &str =
        "kle.functional-tab-position-reorder-index.v1";

    pub(in crate::source_closure::functional_frame_intake) fn case_for_schema(
        schema: &str,
    ) -> Option<ReorderCase> {
        match schema {
            Self::SCHEMA => Some(ReorderCase::Transfer),
            Self::UNGROUP_SCHEMA => Some(ReorderCase::Ungroup),
            Self::POSITION_SCHEMA => Some(ReorderCase::Position),
            _ => None,
        }
    }

    pub(in crate::source_closure::functional_frame_intake) fn case(
        &self,
    ) -> Result<ReorderCase, String> {
        const INVALID: &str = "invalid tab reorder functional stage index";
        if self.input_origin != "synthetic_raw_input"
            || self.dimensions.0 == 0
            || self.dimensions.1 == 0
        {
            return Err(INVALID.into());
        }
        Self::case_for_schema(&self.schema).ok_or_else(|| INVALID.into())
    }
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
        let case = index.case()?;
        let [input, applied, settled] = case.stages();
        let input = self.read_frame(input, index.dimensions)?;
        let applied = self.read_frame(applied, index.dimensions)?;
        let settled = self.read_frame(settled, index.dimensions)?;
        let Host::Text {
            path,
            binding_epoch,
            ..
        } = &applied.host.after
        else {
            return Err("same-position reorder must preserve the active text document".into());
        };
        let (before, after, before_index, after_index) =
            workspace::validate_reorder(self.root, path, case)?;
        validate_frames(
            &input,
            &applied,
            &settled,
            case,
            (before_index, after_index),
        )?;
        let effect: ReorderEffect = read_json(self.root, EFFECT, "tab reorder effect")?;
        effect.validate(
            (&input, &applied, &settled),
            case,
            *binding_epoch,
            (&before, &after),
        )
    }
}

fn validate_frames(
    input: &Forwarding,
    applied: &Forwarding,
    settled: &Forwarding,
    case: ReorderCase,
    indices: (usize, usize),
) -> Result<(), String> {
    let hosts_ok = match case {
        ReorderCase::Position => position::validate_hosts(input, applied, settled, indices),
        ReorderCase::Transfer | ReorderCase::Ungroup => [
            &input.host.after,
            &applied.host.before,
            &applied.host.after,
            &settled.host.before,
            &settled.host.after,
        ]
        .into_iter()
        .all(|state| state == &input.host.before),
    };
    if !hosts_ok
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
        case: ReorderCase,
        binding_epoch: u64,
        (before, after): (&str, &str),
    ) -> Result<(), String> {
        if self.schema != "kle.tab-reorder-effect-diagnostic.v1"
            || self.operation != case.expected_operation()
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
