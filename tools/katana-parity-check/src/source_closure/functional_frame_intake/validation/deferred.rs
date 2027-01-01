use super::super::model::Forwarding;
use super::Intake;
use crate::source_closure::consumer_artifact_intake::files::safe_file;
use crate::source_closure::fingerprint::sha256_hex;
use serde::Deserialize;
use std::{fs, path::Path};

mod effect;
mod transitions;
pub(super) mod workspace;
const DEFERRED_STAGE_COUNT: usize = 3;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure::functional_frame_intake) struct DeferredIndex {
    schema: String,
    input_origin: String,
    workspace_group_key: String,
    input_stage: String,
    applied_stage: String,
    settled_stage: String,
    dimensions: (u32, u32),
}

impl DeferredIndex {
    pub(in crate::source_closure::functional_frame_intake) const SCHEMA: &str =
        "kle.functional-deferred-tab-index.v1";
    pub(in crate::source_closure::functional_frame_intake) const SCHEMA_WITH_EFFECT: &str =
        "kle.functional-deferred-tab-index.v2";
    pub(in crate::source_closure::functional_frame_intake) const SCHEMA_EXPANSION: &str =
        "kle.functional-deferred-tab-index.v3";
    pub(in crate::source_closure::functional_frame_intake) const SCHEMA_CLEAR_ACTIVE: &str =
        "kle.functional-deferred-tab-index.v4";
    pub(in crate::source_closure::functional_frame_intake) const SCHEMA_PRESERVE_OUTSIDE_ACTIVE:
        &str = "kle.functional-deferred-tab-index.v5";

    pub(in crate::source_closure::functional_frame_intake) fn stage_ids(
        &self,
    ) -> [&str; DEFERRED_STAGE_COUNT] {
        [&self.input_stage, &self.applied_stage, &self.settled_stage]
    }

    fn check(&self) -> Result<(), String> {
        if !matches!(
            self.schema.as_str(),
            Self::SCHEMA
                | Self::SCHEMA_WITH_EFFECT
                | Self::SCHEMA_EXPANSION
                | Self::SCHEMA_CLEAR_ACTIVE
                | Self::SCHEMA_PRESERVE_OUTSIDE_ACTIVE
        ) || self.input_origin != "synthetic_raw_input"
            || self.workspace_group_key.trim().is_empty()
            || self.dimensions.0 == 0
            || self.dimensions.1 == 0
        {
            return Err("invalid deferred tab evidence header".into());
        }
        Ok(())
    }
}

impl Intake<'_> {
    pub(in crate::source_closure::functional_frame_intake) fn validate_deferred(
        mut self,
        index: &DeferredIndex,
    ) -> Result<(), String> {
        index.check()?;
        for stage in [
            &index.input_stage,
            &index.applied_stage,
            &index.settled_stage,
        ] {
            Self::stage_id(stage)?;
            if !self.ids.insert(stage.clone()) {
                return Err("duplicate deferred tab stage ID".into());
            }
        }
        let input = self.read_frame(&index.input_stage, index.dimensions)?;
        let applied = self.read_frame(&index.applied_stage, index.dimensions)?;
        let settled = self.read_frame(&index.settled_stage, index.dimensions)?;
        validate_visible_transition(index, &input, &applied, &settled)?;
        let workspace_hashes = validate_workspace(self.root, index, (&input, &applied, &settled))?;
        validate_effect(
            self.root,
            index,
            (&input, &applied, &settled),
            (&workspace_hashes.0, &workspace_hashes.1),
        )?;
        Ok(())
    }
}

fn validate_visible_transition(
    index: &DeferredIndex,
    input: &Forwarding,
    applied: &Forwarding,
    settled: &Forwarding,
) -> Result<(), String> {
    if index.schema == DeferredIndex::SCHEMA_CLEAR_ACTIVE
        && (input.pixel_hash == applied.pixel_hash
            || input.pixel_hash == settled.pixel_hash
            || input.accessibility_snapshot_hash == applied.accessibility_snapshot_hash
            || input.accessibility_snapshot_hash == settled.accessibility_snapshot_hash)
    {
        return Err(
            "deferred tab clear-active frames do not show a visible and accessibility transition"
                .into(),
        );
    }
    if index.schema == DeferredIndex::SCHEMA_PRESERVE_OUTSIDE_ACTIVE
        && (input.pixel_hash == applied.pixel_hash
            || input.pixel_hash == settled.pixel_hash
            || input.accessibility_snapshot_hash == applied.accessibility_snapshot_hash
            || input.accessibility_snapshot_hash == settled.accessibility_snapshot_hash)
    {
        return Err("deferred tab preserve-active frames do not show a visible and accessibility transition".into());
    }
    Ok(())
}

fn validate_effect(
    root: &Path,
    index: &DeferredIndex,
    frames: (&Forwarding, &Forwarding, &Forwarding),
    workspace_hashes: (&str, &str),
) -> Result<(), String> {
    if matches!(
        index.schema.as_str(),
        DeferredIndex::SCHEMA_WITH_EFFECT
            | DeferredIndex::SCHEMA_EXPANSION
            | DeferredIndex::SCHEMA_CLEAR_ACTIVE
            | DeferredIndex::SCHEMA_PRESERVE_OUTSIDE_ACTIVE
    ) {
        effect::validate(
            root,
            &index.workspace_group_key,
            frames,
            index.schema == DeferredIndex::SCHEMA_CLEAR_ACTIVE,
            workspace_hashes,
        )?;
    }
    Ok(())
}

fn validate_workspace(
    root: &Path,
    index: &DeferredIndex,
    (input, applied, settled): (&Forwarding, &Forwarding, &Forwarding),
) -> Result<(String, String), String> {
    let before_bytes = read_workspace_bytes(root, "workspace-before.json", "workspace before")?;
    let after_bytes = read_workspace_bytes(root, "workspace-after.json", "workspace after")?;
    let before: workspace::Snapshot = serde_json::from_slice(&before_bytes)
        .map_err(|error| format!("workspace before is invalid: {error}"))?;
    let after: workspace::Snapshot = serde_json::from_slice(&after_bytes)
        .map_err(|error| format!("workspace after is invalid: {error}"))?;
    let hashes = (sha256_hex(&before_bytes), sha256_hex(&after_bytes));
    if index.schema == DeferredIndex::SCHEMA_CLEAR_ACTIVE {
        let before_path = transitions::check_clear_active(input, applied, settled)?;
        before.validate_clear_active(after, &index.workspace_group_key, before_path)?;
    } else if index.schema == DeferredIndex::SCHEMA_PRESERVE_OUTSIDE_ACTIVE {
        let active_path = transitions::check_preserve_outside_active(input, applied, settled)?;
        before.validate_preserve_outside_active(after, &index.workspace_group_key, active_path)?;
    } else if index.schema == DeferredIndex::SCHEMA_EXPANSION {
        let active_path = transitions::check_expansion(input, applied, settled)?;
        before.validate_expansion(after, &index.workspace_group_key, active_path)?;
    } else {
        let paths = transitions::check_transition(input, applied, settled)?;
        before.validate_collapse(after, &index.workspace_group_key, paths)?;
    }
    Ok(hashes)
}

fn read_workspace_bytes(root: &Path, relative: &str, kind: &str) -> Result<Vec<u8>, String> {
    let path = safe_file(root, relative, kind)?;
    fs::read(path).map_err(|error| format!("{kind} cannot be read: {error}"))
}
