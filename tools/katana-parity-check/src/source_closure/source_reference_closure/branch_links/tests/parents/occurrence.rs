#![cfg(test)]

use super::super::{assertions, fixture::Case};

pub(super) fn occurrence(case: &Case<'_>) -> Result<(), String> {
    for field in [
        "row_identity",
        "occurrence_identity",
        "ordered_candidate_set_sha256",
    ] {
        contract_field(case, field)?;
    }
    contract_field(case, "ordinal")?;
    candidate_order(case)
}

fn contract_field(case: &Case<'_>, field: &str) -> Result<(), String> {
    assertions::binding(case, "embedded semantic memberships", |binding| {
        let mut value = serde_json::to_value(&binding.semantic_memberships)
            .map_err(|error| error.to_string())?;
        let entries = value
            .pointer_mut("/captured/catalog/role_contract/entries")
            .and_then(serde_json::Value::as_array_mut)
            .ok_or("missing full role contract")?;
        let entry = entries.first_mut().ok_or("empty genuine role contract")?;
        let before = entry[field].clone();
        entry[field] = if field == "ordinal" {
            (before.as_u64().ok_or("ordinal missing")? + 1).into()
        } else {
            format!("{}foreign", before.as_str().ok_or("full identity missing")?).into()
        };
        assert_ne!(entry[field], before);
        binding.semantic_memberships =
            serde_json::from_value(value).map_err(|error| error.to_string())?;
        Ok(())
    })
}

fn candidate_order(case: &Case<'_>) -> Result<(), String> {
    assertions::binding(case, "embedded reference rows differ", |binding| {
        let mut value = serde_json::to_value(&binding.semantic_memberships)
            .map_err(|error| error.to_string())?;
        let candidates = candidate_pair(&mut value)?;
        const PAIR: usize = 2;
        assert_eq!(candidates.len(), PAIR);
        assert_ne!(candidates[0], candidates[1]);
        let before = candidates.clone();
        candidates.swap(0, 1);
        assert_ne!(*candidates, before);
        assert_eq!(
            candidates
                .iter()
                .zip(&before)
                .filter(|(left, right)| left != right)
                .count(),
            PAIR
        );
        binding.semantic_memberships =
            serde_json::from_value(value).map_err(|error| error.to_string())?;
        Ok(())
    })
}

fn candidate_pair(value: &mut serde_json::Value) -> Result<&mut Vec<serde_json::Value>, String> {
    let rows = value
        .pointer_mut("/captured/catalog/references/rows")
        .and_then(serde_json::Value::as_array_mut)
        .ok_or("reference rows missing")?;
    let row = rows
        .iter_mut()
        .find(|row| row["requirement_id"] == "replace.current")
        .ok_or("genuine Replace row missing")?;
    let occurrences = row["occurrences"]
        .as_array_mut()
        .ok_or("occurrences missing")?;
    let occurrence = occurrences
        .iter_mut()
        .find(|item| {
            item["content"]
                .as_str()
                .is_some_and(|content| content.ends_with("DocumentEditOps::handle_replace_text"))
        })
        .ok_or("genuine signature/implementation pair missing")?;
    occurrence["candidates"]
        .as_array_mut()
        .ok_or_else(|| "candidate pair missing".into())
}
