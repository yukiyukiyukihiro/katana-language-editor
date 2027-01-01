use serde_json::{Value, to_value};

use crate::source_closure::{
    requirement_binding::RequirementBindingResult,
    source_action_binding::SourceActionBindingReport,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

const T2_UNORDERED: &[&str] = &["bindings", "unresolved", "unbound_branches"];
const T3_UNORDERED: &[&str] = &[
    "candidates",
    "unresolved",
    "unmatched_requirement_binding_ids",
];
const STRUCTURED_UNORDERED: &[&str] = &[
    "candidates",
    "unmatched_requirement_binding_ids",
    "zero_reference_routes",
    "requirement_unresolved",
    "unbound_branches",
    "source_action_unresolved",
];
#[cfg(test)]
const UNRESOLVED_MULTIPLICITY: usize = 3;

#[derive(PartialEq)]
struct Parents {
    t2: Value,
    t3: Value,
    structured: Value,
}

pub(super) fn verify(
    t2: &RequirementBindingResult,
    t3: &SourceActionBindingReport,
    structured: &StructuredLeafCandidatesReport,
    canonical_t2: &RequirementBindingResult,
    canonical_t3: &SourceActionBindingReport,
    canonical_structured: &StructuredLeafCandidatesReport,
) -> Result<(), String> {
    if parents(t2, t3, structured)? != parents(canonical_t2, canonical_t3, canonical_structured)? {
        return Err("file.save parents are not the canonical records from this capture".into());
    }
    Ok(())
}

fn parents(
    t2: &RequirementBindingResult,
    t3: &SourceActionBindingReport,
    structured: &StructuredLeafCandidatesReport,
) -> Result<Parents, String> {
    Ok(Parents {
        t2: canonical_records(to_value(t2), T2_UNORDERED, &["fingerprint"])?,
        t3: canonical_records(
            to_value(t3),
            T3_UNORDERED,
            &["fingerprint", "requirement_binding_fingerprint"],
        )?,
        structured: canonical_records(
            to_value(structured),
            STRUCTURED_UNORDERED,
            &[
                "fingerprint",
                "requirement_binding_fingerprint",
                "source_action_binding_fingerprint",
            ],
        )?,
    })
}

fn canonical_records(
    value: Result<Value, serde_json::Error>,
    unordered: &[&str],
    volatile: &[&str],
) -> Result<Value, String> {
    let mut value = value.map_err(|error| error.to_string())?;
    let object = value
        .as_object_mut()
        .ok_or("canonical parent must serialize as an object")?;
    for field in volatile {
        object.remove(*field);
    }
    for field in unordered {
        sort_records(
            object
                .get_mut(*field)
                .ok_or_else(|| format!("canonical parent missing {field}"))?,
            field,
        )?;
    }
    Ok(value)
}

fn sort_records(value: &mut Value, field: &str) -> Result<(), String> {
    let records = value
        .as_array_mut()
        .ok_or_else(|| format!("canonical parent {field} is not an array"))?;
    let mut keyed = records
        .drain(..)
        .map(|record| serde_json::to_string(&record).map(|key| (key, record)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    keyed.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    records.extend(keyed.into_iter().map(|(_, record)| record));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{UNRESOLVED_MULTIPLICITY, sort_records};
    use serde_json::json;

    #[test]
    fn canonical_unresolved_preserves_multiplicity_while_ignoring_order() -> Result<(), String> {
        let mut left = json!([{"id": "b"}, {"id": "a"}, {"id": "a"}]);
        let mut right = json!([{"id": "a"}, {"id": "b"}, {"id": "a"}]);
        sort_records(&mut left, "unresolved")?;
        sort_records(&mut right, "unresolved")?;
        assert_eq!(left, right);
        assert_eq!(left.as_array().map(Vec::len), Some(UNRESOLVED_MULTIPLICITY));
        Ok(())
    }

    #[test]
    fn canonical_unresolved_added_or_missing_duplicate_remains_different() -> Result<(), String> {
        let mut canonical = json!([{"id": "a"}, {"id": "a"}]);
        let mut missing = json!([{"id": "a"}]);
        let mut extra = json!([{"id": "a"}, {"id": "a"}, {"id": "a"}]);
        sort_records(&mut canonical, "unresolved")?;
        sort_records(&mut missing, "unresolved")?;
        sort_records(&mut extra, "unresolved")?;
        assert_ne!(canonical, missing);
        assert_ne!(canonical, extra);
        Ok(())
    }
}
