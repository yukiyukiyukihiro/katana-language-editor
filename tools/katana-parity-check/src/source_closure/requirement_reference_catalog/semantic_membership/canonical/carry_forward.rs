use super::super::super::model::Catalog;
use super::{identity, validation_context::ValidationContext};
use crate::source_closure::artifact_model::BranchCatalogArtifact;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RetainedReason {
    pub(super) pointer: String,
    pub(super) canonical_value: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CarryForwardObligation {
    pub(super) baseline_actual_bytes_sha256: String,
    pub(super) set_ordinal: usize,
    pub(super) record_ordinal: usize,
    pub(super) set_kind: String,
    pub(super) pointer: String,
    pub(super) id: String,
    pub(super) record_sha256: String,
    pub(super) original_reasons: Vec<RetainedReason>,
    pub(super) mapping_state: String,
    pub(super) current_locator: Option<String>,
}

const KINDS: [&str; 10] = [
    "root",
    "requirement_rows",
    "inventory_entries",
    "source_files",
    "branches",
    "unclassified_branch_ids",
    "t2_unbound",
    "t2_unresolved",
    "t3_unresolved",
    "semantic_rows_subset",
];

pub(super) fn build(
    context: &ValidationContext,
    _refs: &Catalog,
    branches: &BranchCatalogArtifact,
) -> Result<Vec<CarryForwardObligation>, String> {
    if context.baseline.sets.len() != KINDS.len() {
        return Err("baseline must contain ten ordered sets".into());
    }
    let mut current = std::collections::BTreeMap::<&str, Vec<(usize, String)>>::new();
    for (ordinal, branch) in branches.branches.iter().enumerate() {
        current.entry(branch.branch_id.as_str()).or_default().push((
            ordinal,
            identity::digest("kle.stage-a.retained-record.v1", branch)?,
        ));
    }
    let mut obligations = Vec::new();
    for (set_ordinal, set) in context.baseline.sets.iter().enumerate() {
        for (record_ordinal, record) in set.records.iter().enumerate() {
            obligations.push(project_obligation(
                context,
                record,
                set_ordinal,
                record_ordinal,
                &current,
            ));
        }
    }
    Ok(obligations)
}

pub(super) fn collect_reasons(
    value: &Value,
    pointer: &str,
    out: &mut Vec<RetainedReason>,
) -> Result<(), String> {
    match value {
        Value::Object(fields) => {
            for (name, child) in fields {
                let escaped = name.replace('~', "~0").replace('/', "~1");
                let path = format!("{pointer}/{escaped}");
                if name.contains("unresolved") || name.contains("reason") {
                    out.push(RetainedReason {
                        pointer: path,
                        canonical_value: String::from_utf8(identity::canonical(child)?)
                            .map_err(|error| error.to_string())?,
                    });
                } else {
                    collect_reasons(child, &path, out)?;
                }
            }
        }
        Value::Array(values) => {
            for (n, child) in values.iter().enumerate() {
                collect_reasons(child, &format!("{pointer}/{n}"), out)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn project_obligation(
    context: &ValidationContext,
    record: &super::super::retention::Record,
    set_ordinal: usize,
    record_ordinal: usize,
    current: &std::collections::BTreeMap<&str, Vec<(usize, String)>>,
) -> CarryForwardObligation {
    let locator = current_locator(record, set_ordinal, current);
    CarryForwardObligation {
        baseline_actual_bytes_sha256: context.baseline.actual_bytes_sha256.clone(),
        set_ordinal,
        record_ordinal,
        set_kind: KINDS[set_ordinal].into(),
        pointer: record.pointer.clone(),
        id: record.id.clone(),
        record_sha256: record.record_sha256.clone(),
        original_reasons: context.retained_reasons[set_ordinal][record_ordinal].clone(),
        mapping_state: if locator.is_some() {
            "mapped_open"
        } else {
            "unmapped_open"
        }
        .into(),
        current_locator: locator,
    }
}

fn current_locator(
    record: &super::super::retention::Record,
    set_ordinal: usize,
    current: &std::collections::BTreeMap<&str, Vec<(usize, String)>>,
) -> Option<String> {
    /* WHY: 名前やdigest一致だけで歴史的義務を解消しない。row/branchは一意locatorだけを残す。 */
    if !matches!(set_ordinal, 4..=6) {
        return None;
    }
    let candidates = current
        .get(record.id.as_str())
        .into_iter()
        .flatten()
        .filter(|(_, hash)| hash == &record.record_sha256)
        .map(|(ordinal, _)| format!("/branch_catalog/branches/{ordinal}"))
        .collect::<Vec<_>>();
    if let [one] = candidates.as_slice() {
        Some(one.clone())
    } else {
        None
    }
}
