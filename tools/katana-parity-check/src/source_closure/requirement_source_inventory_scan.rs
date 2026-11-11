use std::collections::{BTreeMap, BTreeSet};

use super::requirement_source_inventory::{
    RequirementSourceInventoryEntry, RequirementSourceReference,
};

#[path = "requirement_source_inventory_scan_row.rs"]
mod row_builder;

pub(in crate::source_closure) use row_builder::row;

#[derive(Default)]
pub(super) struct Facts {
    pub(super) provenance: BTreeSet<String>,
    pub(super) unresolved: BTreeSet<String>,
}

pub(super) struct RowSources {
    pub(super) references: Vec<RequirementSourceReference>,
    pub(super) unresolved: BTreeSet<String>,
    pub(super) entries: BTreeMap<(String, String), Facts>,
}

pub(super) fn finish(
    entries: BTreeMap<(String, String), Facts>,
) -> Vec<RequirementSourceInventoryEntry> {
    entries
        .into_iter()
        .map(
            |((requirement_id, source_path), facts)| RequirementSourceInventoryEntry {
                requirement_id,
                source_path,
                provenance: facts.provenance.into_iter().collect(),
                unresolved: facts.unresolved.into_iter().collect(),
            },
        )
        .collect()
}

fn add(entries: &mut BTreeMap<(String, String), Facts>, id: &str, path: &str, provenance: &str) {
    entries
        .entry((id.to_string(), path.to_string()))
        .or_default()
        .provenance
        .insert(provenance.to_string());
}
