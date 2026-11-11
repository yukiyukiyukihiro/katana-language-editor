use std::collections::BTreeMap;
use std::path::Path;

use super::model::{Bundle, ProfileEvidence};
use crate::source_closure::artifact_model::{LeafStatusRecord, StorybookArtifactEntry};
use crate::source_closure::execution_record_model::ExecutionRecord;
use crate::source_closure::generic_interaction_mapping::GenericInteractionMapping;

mod profile_stages;
mod records;

use profile_stages::load_profile_stages;
use records::{reconstruct_leaf_records, sort_executions, sort_storybook};

pub(super) struct Reconstruction {
    pub(super) leafs: Vec<LeafStatusRecord>,
    pub(super) executions: Vec<ExecutionRecord>,
    pub(super) storybook: Vec<StorybookArtifactEntry>,
}

pub(super) fn reconstruct(
    root: &Path,
    loaded: &super::super::load::LoadedArtifacts,
    mapping: &GenericInteractionMapping,
    bundle: &Bundle,
    source_hash: &str,
    profiles: &BTreeMap<&str, &ProfileEvidence>,
    mut leafs: Vec<LeafStatusRecord>,
) -> Result<Reconstruction, String> {
    leafs.sort_by(|left, right| left.leaf_id.cmp(&right.leaf_id));
    let stages = load_profile_stages(root, loaded, mapping, bundle, source_hash, profiles)?;
    let records = reconstruct_leaf_records(&mut leafs, &stages)?;
    Ok(Reconstruction {
        leafs,
        executions: sort_executions(records.executions),
        storybook: sort_storybook(records.storybook),
    })
}
