use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::identity::digest;
use crate::source_closure::fingerprint::sha256_hex;

use super::baseline_pin::{RAW_SHA256 as PIN, RETAINED_ARRAYS, SEMANTIC_UNCLASSIFIED_COUNT};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct Baseline {
    pub(in crate::source_closure) actual_bytes_sha256: String,
    pub(in crate::source_closure) sets: Vec<RetainedSet>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct RetainedSet {
    pub(in crate::source_closure) pointer: String,
    pub(in crate::source_closure) count: usize,
    pub(in crate::source_closure) ordered_records_sha256: String,
    pub(in crate::source_closure) records: Vec<Record>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct Record {
    pub(in crate::source_closure) pointer: String,
    pub(in crate::source_closure) id: String,
    pub(in crate::source_closure) record_sha256: String,
}

pub(in crate::source_closure) fn authenticate(bytes: &[u8]) -> Result<Value, String> {
    if sha256_hex(bytes) != PIN {
        return Err("baseline diagnostic differs from checker-fixed retention pin".into());
    }
    serde_json::from_slice(bytes).map_err(|error| format!("invalid pinned baseline: {error}"))
}

pub(in crate::source_closure) fn build(bytes: &[u8]) -> Result<Baseline, String> {
    let value = authenticate(bytes)?;
    build_authenticated(&value, &sha256_hex(bytes))
}

pub(in crate::source_closure) fn build_authenticated(
    value: &Value,
    actual_bytes_sha256: &str,
) -> Result<Baseline, String> {
    if actual_bytes_sha256 != PIN {
        return Err("baseline diagnostic differs from checker-fixed retention pin".into());
    }
    let mut sets = retained_array_sets(value)?;
    sets.push(retain_semantic_unclassified_rows(value)?);
    Ok(Baseline {
        actual_bytes_sha256: actual_bytes_sha256.into(),
        sets,
    })
}

fn retain(
    root: &Value,
    pointer: &str,
    values: Vec<(String, &Value)>,
) -> Result<RetainedSet, String> {
    let ordered = values.iter().map(|(_, value)| *value).collect::<Vec<_>>();
    let mut records = Vec::new();
    for (path, value) in &values {
        if root.pointer(path) != Some(*value) {
            return Err(format!(
                "baseline pointer does not address exact record: {path}"
            ));
        }
        let id = value
            .get("requirement_id")
            .or_else(|| value.get("branch_id"))
            .or_else(|| value.get("path"))
            .or_else(|| value.get("schema_version"))
            .and_then(Value::as_str)
            .or_else(|| value.as_str())
            .unwrap_or(path);
        records.push(Record {
            pointer: path.clone(),
            id: id.into(),
            record_sha256: digest("kle.stage-a.retained-record.v1", value)?,
        });
    }
    Ok(RetainedSet {
        pointer: pointer.into(),
        count: records.len(),
        ordered_records_sha256: digest("kle.stage-a.retained-ordered-records.v1", &ordered)?,
        records,
    })
}

fn retained_array_sets(value: &Value) -> Result<Vec<RetainedSet>, String> {
    let mut sets = vec![retain(value, "", vec![(String::new(), value)])?];
    for &(pointer, count) in RETAINED_ARRAYS {
        let array = value
            .pointer(pointer)
            .and_then(Value::as_array)
            .ok_or_else(|| format!("baseline lacks retained array {pointer}"))?;
        if array.len() != count {
            return Err(format!("baseline retained count differs at {pointer}"));
        }
        let records = array
            .iter()
            .enumerate()
            .map(|(index, record)| (format!("{pointer}/{index}"), record))
            .collect();
        sets.push(retain(value, pointer, records)?);
    }
    Ok(sets)
}

fn retain_semantic_unclassified_rows(value: &Value) -> Result<RetainedSet, String> {
    let pointer = "/requirement_source_inventory/rows";
    let rows = value
        .pointer(pointer)
        .and_then(Value::as_array)
        .ok_or("baseline rows missing")?;
    let semantic = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| {
            row.get("unresolved")
                .and_then(Value::as_array)
                .is_some_and(|reasons| {
                    reasons.iter().any(|reason| {
                        reason.as_str().is_some_and(|text| {
                            text.starts_with("unclassified semantic reference:")
                        })
                    })
                })
        })
        .map(|(index, row)| (format!("{pointer}/{index}"), row))
        .collect::<Vec<_>>();
    if semantic.len() != SEMANTIC_UNCLASSIFIED_COUNT {
        return Err("baseline semantic-unclassified population differs".into());
    }
    retain(value, pointer, semantic)
}
