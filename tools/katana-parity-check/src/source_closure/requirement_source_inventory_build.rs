use std::collections::{BTreeMap, BTreeSet};

use super::artifact_model::SourceClosureArtifact;
use super::requirement_source_inventory::{
    RequirementSourceInventoryReport, RequirementSourceInventoryRow,
};
use super::requirement_source_inventory_scan::{Facts, RowSources};
use super::source_requirement_alias_ledger::{AliasEntry, RequirementSourceAliasLedger};

pub(super) fn build(
    bytes: &[u8],
    source: &SourceClosureArtifact,
    aliases: &[AliasEntry],
) -> Result<RequirementSourceInventoryReport, String> {
    let source_rows = read_source_rows(bytes)?;
    let ids = source_rows
        .iter()
        .map(|row| row.requirement_id.as_str())
        .collect::<BTreeSet<_>>();
    let indexed = index_aliases(aliases, &ids)?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    let mut all: BTreeMap<(String, String), Facts> = BTreeMap::new();
    for row in source_rows {
        append_row(row, source, &indexed, &mut seen, &mut rows, &mut all)?;
    }
    Ok(finish_report(bytes, rows, all))
}

fn finish_report(
    bytes: &[u8],
    rows: Vec<RequirementSourceInventoryRow>,
    entries: BTreeMap<(String, String), Facts>,
) -> RequirementSourceInventoryReport {
    RequirementSourceInventoryReport {
        requirements_sha256: super::fingerprint::sha256_hex(bytes),
        rows,
        entries: super::requirement_source_inventory_scan::finish(entries),
    }
}

fn append_row(
    row: super::source_requirement_alias_parser::RequirementSourceRow,
    source: &SourceClosureArtifact,
    indexed: &BTreeMap<&str, Vec<&AliasEntry>>,
    seen: &mut BTreeSet<String>,
    rows: &mut Vec<RequirementSourceInventoryRow>,
    all: &mut BTreeMap<(String, String), Facts>,
) -> Result<(), String> {
    if !seen.insert(row.requirement_id.clone()) {
        return Err(format!("duplicate requirement id: {}", row.requirement_id));
    }
    let (inventory_row, entries) = scan_row(&row, source, indexed.get(row.requirement_id.as_str()));
    rows.push(inventory_row);
    merge_entries(entries, all);
    Ok(())
}

fn merge_entries(
    entries: BTreeMap<(String, String), Facts>,
    all: &mut BTreeMap<(String, String), Facts>,
) {
    for (key, facts) in entries {
        all.entry(key)
            .or_default()
            .provenance
            .extend(facts.provenance);
    }
}

fn read_source_rows(
    bytes: &[u8],
) -> Result<Vec<super::source_requirement_alias_parser::RequirementSourceRow>, String> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| format!("editor requirements input is not UTF-8: {error}"))?;
    RequirementSourceAliasLedger::requirement_source_rows(text)
}

type RowSourceFacts = BTreeMap<(String, String), Facts>;

fn scan_row(
    row: &super::source_requirement_alias_parser::RequirementSourceRow,
    source: &SourceClosureArtifact,
    aliases: Option<&Vec<&AliasEntry>>,
) -> (RequirementSourceInventoryRow, RowSourceFacts) {
    let RowSources {
        references,
        unresolved,
        entries,
    } = super::requirement_source_inventory_scan::row(
        &row.requirement_id,
        &row.source_cell,
        source,
        aliases,
    );
    (
        RequirementSourceInventoryRow {
            requirement_id: row.requirement_id.clone(),
            source_cell: row.source_cell.clone(),
            references,
            unresolved: unresolved.into_iter().collect(),
        },
        entries,
    )
}

fn index_aliases<'a>(
    aliases: &'a [AliasEntry],
    ids: &BTreeSet<&str>,
) -> Result<BTreeMap<&'a str, Vec<&'a AliasEntry>>, String> {
    let mut result = BTreeMap::new();
    let mut keys = BTreeSet::new();
    for alias in aliases {
        if !ids.contains(alias.requirement_id.as_str()) {
            return Err(format!(
                "alias has unknown requirement id: {}",
                alias.requirement_id
            ));
        }
        if !keys.insert((alias.requirement_id.as_str(), alias.source_path.as_str())) {
            return Err(format!(
                "duplicate alias source: {}:{}",
                alias.requirement_id, alias.source_path
            ));
        }
        result
            .entry(alias.requirement_id.as_str())
            .or_insert_with(Vec::new)
            .push(alias);
    }
    Ok(result)
}
