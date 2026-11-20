#![cfg(test)]

use super::super::{Qualification, hash};
use super::{
    fixture::{self, Case},
    oracle,
};

pub(super) fn distinct(case: &Case<'_>) -> Result<(), String> {
    let execution = &case.reference.branch_links.rows[fixture::execution(case)?];
    let support = &case.reference.branch_links.rows[fixture::support(case)?];
    assert!(matches!(
        execution.qualification,
        Qualification::ExecutionRequired { .. }
    ));
    assert!(matches!(
        support.qualification,
        Qualification::TestSourceSupportOpen { .. }
    ));
    assert!(execution.occurrence_identity.is_some());
    assert_eq!(support.occurrence_identity, None);
    assert_ne!(execution.owner, support.owner);
    assert_ne!(execution.branch_id, support.branch_id);
    assert!(
        !case
            .fixture
            .binding
            .source_completeness_with_reference(case.reference)?
            .is_empty()
    );
    Ok(())
}

pub(super) fn raw(case: &Case<'_>) -> Result<(), String> {
    let before = oracle::snapshot(case.fixture)?;
    let before_hash = hash(&(
        &case.fixture.binding.t2,
        &case.fixture.binding.t3,
        &case.fixture.binding.structured,
    ))
    .map_err(|error| error.to_string())?;
    case.reference
        .require_branch_relations(&case.fixture.binding)?;
    assert_eq!(
        oracle::old_wire(case)?,
        oracle::encode(&case.fixture.binding.reference_closure)?
    );
    assert_eq!(before, oracle::snapshot(case.fixture)?);
    assert_eq!(
        before_hash,
        hash(&(
            &case.fixture.binding.t2,
            &case.fixture.binding.t3,
            &case.fixture.binding.structured
        ))
        .map_err(|error| error.to_string())?
    );
    assert_eq!(
        case.fixture.binding.t2.unbound_branches,
        case.fixture.binding.structured.unbound_branches
    );
    Ok(())
}

pub(super) fn unknown(case: &Case<'_>) -> Result<(), String> {
    const HELPERS: &[&str] = &["impl::is_openable_file", "impl::append_extensions"];
    for helper in HELPERS {
        let rows = case
            .reference
            .branch_links
            .rows
            .iter()
            .filter(|row| {
                row.owner == *helper
                    && case.fixture.binding.t2.unbound_branches[row.ordinal].file
                        == super::super::test_support::PATH
            })
            .collect::<Vec<_>>();
        assert!(
            !rows.is_empty(),
            "actual helper fixture must exist: {helper}"
        );
        assert!(
            rows.iter()
                .all(|row| row.qualification == Qualification::Open)
        );
    }
    assert!(!case.fixture.binding.t3.unresolved.is_empty());
    reject_unknown_rescue(case)
}

fn reject_unknown_rescue(case: &Case<'_>) -> Result<(), String> {
    let original = &case.reference.branch_links.rows;
    let unknown = original
        .iter()
        .position(|row| row.qualification == Qualification::Open)
        .ok_or("genuine unknown branch missing")?;
    let execution = fixture::execution(case)?;
    super::assertions::claims(case, 1, "role differs", |rows| {
        rows[unknown].qualification = rows[execution].qualification.clone();
        Ok(1)
    })
}

pub(super) fn residuals(case: &Case<'_>) -> Result<(), String> {
    let before = oracle::encode(&case.fixture.binding.semantic_memberships)?;
    let errors = case
        .fixture
        .binding
        .source_completeness_with_reference(case.reference)?;
    assert!(
        errors
            .iter()
            .any(|error| error == "canonical binding has unresolved or unbound T2 population")
    );
    assert!(
        errors.iter().any(
            |error| error == "canonical binding has unresolved structured candidate population"
        )
    );
    assert!(!case.fixture.branches.unclassified_branch_ids.is_empty());
    retained_open(case)?;
    assert_eq!(
        before,
        oracle::encode(&case.fixture.binding.semantic_memberships)?
    );
    Ok(())
}

fn retained_open(case: &Case<'_>) -> Result<(), String> {
    const RETAINED_SETS: usize = 10;
    let semantic = serde_json::to_value(&case.fixture.binding.semantic_memberships)
        .map_err(|error| error.to_string())?;
    let retained = semantic
        .pointer("/captured/catalog/carry_forward_obligations")
        .and_then(serde_json::Value::as_array)
        .ok_or("historical obligations missing")?;
    assert!(
        retained
            .iter()
            .any(|row| row["mapping_state"] == "mapped_open")
    );
    let sets = semantic
        .pointer("/captured/catalog/retained_baseline/sets")
        .and_then(serde_json::Value::as_array)
        .ok_or("ten retained sets missing")?;
    assert_eq!(sets.len(), RETAINED_SETS);
    Ok(())
}
