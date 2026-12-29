use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use super::validation_context::ValidationContext;
use crate::source_closure::reference_number::canonical_index;
use crate::source_closure::requirement_reference_catalog::{
    model::{Catalog, RequirementRow},
    semantic_membership::retention::Record,
};

const ROWS: &str = "/requirement_source_inventory/rows/";
const ENTRIES: &str = "/requirement_source_inventory/entries/";

#[derive(Deserialize)]
pub(super) struct BaselineRequirements {
    rows: Vec<BaselineRow>,
    entries: Vec<BaselineEntry>,
}

#[derive(Deserialize)]
struct BaselineRow {
    requirement_id: String,
    source_cell: String,
}

#[derive(Deserialize)]
struct BaselineEntry {
    requirement_id: String,
    source_path: String,
}

impl BaselineRequirements {
    pub(super) fn from_retained(value: &Value) -> Result<Self, String> {
        let inventory = value
            .get("requirement_source_inventory")
            .ok_or("retained requirement inventory is missing")?;
        Self::deserialize(inventory)
            .map_err(|error| format!("retained requirement inventory: {error}"))
    }
}

pub(super) struct CurrentRequirements<'a> {
    rows: BTreeMap<&'a str, Vec<(usize, &'a RequirementRow)>>,
}

impl<'a> CurrentRequirements<'a> {
    pub(super) fn new(catalog: &'a Catalog) -> Self {
        let mut rows = BTreeMap::<_, Vec<_>>::new();
        for (ordinal, row) in catalog.rows.iter().enumerate() {
            rows.entry(row.requirement_id.as_str())
                .or_default()
                .push((ordinal, row));
        }
        Self { rows }
    }

    pub(super) fn locate(
        &self,
        context: &ValidationContext,
        record: &Record,
        kind: &str,
    ) -> Option<String> {
        let [(ordinal, current)] = self.rows.get(record.id.as_str())?.as_slice() else {
            return None;
        };
        let row_locator = format!("/references/rows/{ordinal}");
        let baseline = &context.baseline_requirements;
        match kind {
            "requirement_rows" | "semantic_rows_subset" => {
                let previous = baseline.rows.get(pointer_index(&record.pointer, ROWS)?)?;
                (previous.requirement_id == record.id
                    && previous.source_cell == current.source_cell.trim())
                .then_some(row_locator)
            }
            "inventory_entries" => {
                let previous = baseline
                    .entries
                    .get(pointer_index(&record.pointer, ENTRIES)?)?;
                if previous.requirement_id != record.id {
                    return None;
                }
                let sha256 = context
                    .baseline_source_anchors
                    .files
                    .get(&previous.source_path)?;
                let occurrence = unique_file_occurrence(current, &previous.source_path, sha256)?;
                Some(format!("{row_locator}/occurrences/{occurrence}"))
            }
            _ => None,
        }
    }
}

fn pointer_index(pointer: &str, prefix: &str) -> Option<usize> {
    canonical_index(pointer.strip_prefix(prefix)?)
}

fn unique_file_occurrence(row: &RequirementRow, path: &str, sha256: &str) -> Option<usize> {
    let mut matching = row
        .occurrences
        .iter()
        .enumerate()
        .filter(|(_, occurrence)| {
            occurrence
                .authenticated_files()
                .any(|file| file.path == path && file.sha256 == sha256)
        });
    let (ordinal, _) = matching.next()?;
    matching.next().is_none().then_some(ordinal)
}

#[cfg(test)]
mod tests {
    use super::{ENTRIES, ROWS, pointer_index};

    #[test]
    fn retained_pointers_use_only_canonical_indices_in_the_expected_collection() {
        for prefix in [ROWS, ENTRIES] {
            for index in [0, 9, 10, usize::MAX] {
                assert_eq!(
                    pointer_index(&format!("{prefix}{index}"), prefix),
                    Some(index)
                );
            }
            for suffix in ["", "-1", "+1", "00", "01", " 1", "1/", "1.0", "x", ":"] {
                assert_eq!(pointer_index(&format!("{prefix}{suffix}"), prefix), None);
            }
            let overflow = format!("{prefix}{}0", usize::MAX);
            assert_eq!(pointer_index(&overflow, prefix), None);
        }
        assert_eq!(pointer_index(&format!("{ROWS}0"), ENTRIES), None);
    }
}
