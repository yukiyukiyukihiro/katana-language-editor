mod deferred;
mod frame;
pub(super) mod markdown_jump;
mod png;
mod receipt;
pub(super) mod reorder;
mod search;
mod text_commit;
pub(super) use text_commit::validate as validate_text_commit;

use super::model::{INDEX, Pair, StageIndex};
pub(super) use deferred::DeferredIndex;
use std::{collections::BTreeSet, path::Path};

const SHA256_HEX_LENGTH: usize = 64;

pub(super) struct Intake<'a> {
    root: &'a Path,
    ids: BTreeSet<String>,
    labels: BTreeSet<String>,
    root_identity: Option<String>,
    state_revision: Option<u64>,
    frame_serial: Option<u64>,
    presentation_revision: Option<u64>,
}

impl<'a> Intake<'a> {
    pub(super) fn new(root: &'a Path) -> Self {
        Self {
            root,
            ids: BTreeSet::new(),
            labels: BTreeSet::new(),
            root_identity: None,
            state_revision: None,
            frame_serial: None,
            presentation_revision: None,
        }
    }

    pub(super) fn validate(mut self, index: StageIndex) -> Result<(), String> {
        if index.schema != INDEX
            || index.input_origin != "synthetic_raw_input"
            || index.stage_pairs.is_empty()
        {
            return Err("invalid functional stage index header or empty stage pairs".into());
        }
        for pair in index.stage_pairs {
            self.validate_pair(pair)?;
        }
        Ok(())
    }

    fn validate_pair(&mut self, pair: Pair) -> Result<(), String> {
        if pair.semantic_stage.trim().is_empty() || pair.dimensions.0 == 0 || pair.dimensions.1 == 0
        {
            return Err("invalid functional stage label or dimensions".into());
        }
        if !self.labels.insert(pair.semantic_stage.clone()) {
            return Err("duplicate functional semantic stage".into());
        }
        Self::stage_id(&pair.input_stage)?;
        Self::stage_id(&pair.settled_stage)?;
        if pair.input_stage == pair.settled_stage
            || !self.ids.insert(pair.input_stage.clone())
            || !self.ids.insert(pair.settled_stage.clone())
        {
            return Err("duplicate functional stage ID".into());
        }
        let input = self.read_frame(&pair.input_stage, pair.dimensions)?;
        let settled = self.read_frame(&pair.settled_stage, pair.dimensions)?;
        Self::validate_settled(&input, &settled)
    }

    fn validate_settled(
        input: &super::model::Forwarding,
        settled: &super::model::Forwarding,
    ) -> Result<(), String> {
        if input.host.after != settled.host.before
            || settled.host.before != settled.host.after
            || settled
                .pass_receipts
                .iter()
                .any(|receipt| receipt.event_cardinality != 0)
        {
            return Err("functional settled host state or event cardinality mismatch".into());
        }
        Ok(())
    }

    pub(super) fn stage_id(value: &str) -> Result<(), String> {
        if value.is_empty()
            || value == "."
            || value == ".."
            || value.ends_with('.')
            || value.ends_with(' ')
            || value
                .chars()
                .any(|c| c.is_control() || "\\/:\"<>|?*".contains(c))
            || Self::windows_reserved(value)
        {
            return Err(format!("unsafe functional stage ID: {value:?}"));
        }
        Ok(())
    }

    fn windows_reserved(value: &str) -> bool {
        let stem = value
            .split('.')
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
            || ["COM", "LPT"].iter().any(|prefix| {
                stem.strip_prefix(prefix).is_some_and(|digit| {
                    matches!(
                        digit,
                        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                    )
                })
            })
    }

    pub(super) fn hash(value: &str) -> Result<(), String> {
        if value.len() != SHA256_HEX_LENGTH
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err("invalid lower-case SHA-256 shape".into());
        }
        Ok(())
    }
}
