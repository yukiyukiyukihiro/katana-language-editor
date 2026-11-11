use super::test_support::{FixtureMutation, fixture, rejects};
use crate::source_closure::{
    artifact_model::InactiveProfilePredicate, branch_catalog::source::ParsedSpan,
};

#[path = "branch_metadata.rs"]
mod metadata;

#[test]
fn sibling_span_substitution_is_rejected_even_with_equal_line_kind_and_condition()
-> Result<(), String> {
    let mut changed = fixture()?;
    let nested_id = changed.branch("outer::nested")?.branch_id.clone();
    let sibling_id = changed.branch("outer::sibling")?.branch_id.clone();
    let sibling_span = changed
        .catalog
        .branches
        .iter()
        .find(|branch| branch.branch_id == sibling_id)
        .ok_or("sibling edge missing")?
        .edge
        .span
        .clone();
    let nested = changed
        .catalog
        .branches
        .iter_mut()
        .find(|branch| branch.branch_id == nested_id)
        .ok_or("nested edge missing")?;
    let before = ParsedSpan::parse(&nested.edge.span)?;
    let after = ParsedSpan::parse(&sibling_span)?;
    assert_eq!(before.start_line, after.start_line);
    assert_ne!(before.start_column, after.start_column);
    nested.edge.span = sibling_span;
    rejects(
        &changed,
        "metadata differs from authenticated AST/profile reconstruction",
    )
}

#[test]
fn scope_branch_set_rejects_missing_extra_duplicate_and_reordered_records() -> Result<(), String> {
    let cases: [FixtureMutation; 4] = [
        ("missing", |f| {
            f.catalog.branches.pop();
        }),
        ("extra", |f| {
            let mut branch = f.catalog.branches[0].clone();
            branch.branch_id = "branch:extra".into();
            f.catalog.branches.push(branch);
        }),
        ("duplicate", |f| {
            f.catalog.branches.push(f.catalog.branches[0].clone())
        }),
        ("reordered", |f| f.catalog.branches.swap(0, 1)),
    ];
    for (case, mutate) in cases {
        let mut changed = fixture()?;
        mutate(&mut changed);
        rejects(&changed, "branch records").map_err(|error| format!("{case}: {error}"))?;
    }
    Ok(())
}

#[test]
fn branch_catalog_set_and_edge_reuse_are_independently_rejected() -> Result<(), String> {
    let mut duplicate = fixture()?;
    duplicate
        .branches
        .branches
        .push(duplicate.branches.branches[0].clone());
    rejects(&duplicate, "branch records")?;

    let mut missing = fixture()?;
    missing.branches.branches.pop();
    rejects(&missing, "branch records")?;

    let mut extra = fixture()?;
    let mut record = extra.branches.branches[0].clone();
    record.branch_id = "branch:extra".into();
    extra.branches.branches.push(record);
    rejects(&extra, "branch records")?;

    let mut reused = fixture()?;
    reused.catalog.branches[1].edge.id = reused.catalog.branches[0].edge.id.clone();
    rejects(&reused, "reuses a source edge")
}

#[test]
fn forged_profile_exclusion_cannot_disable_a_canonical_active_sibling() -> Result<(), String> {
    let mut changed = fixture()?;
    let id = changed.branch("outer::sibling")?.branch_id.clone();
    let sibling = changed
        .branches
        .branches
        .iter_mut()
        .find(|branch| branch.branch_id == id)
        .ok_or("sibling missing")?;
    sibling
        .active_profile_ids
        .retain(|id| id != "ubuntu-latest");
    sibling
        .inactive_profile_predicates
        .push(InactiveProfilePredicate {
            profile_id: "ubuntu-latest".into(),
            predicate: "target_os=\"macos\"".into(),
        });
    rejects(
        &changed,
        "metadata differs from authenticated AST/profile reconstruction",
    )
}

#[test]
fn invented_predicate_cannot_replace_canonical_exclusion_metadata() -> Result<(), String> {
    let mut changed = fixture()?;
    let id = changed.branch("outer::nested")?.branch_id.clone();
    let nested = changed
        .branches
        .branches
        .iter_mut()
        .find(|branch| branch.branch_id == id)
        .ok_or("nested missing")?;
    let exclusion = nested
        .inactive_profile_predicates
        .first_mut()
        .ok_or("exclusion missing")?;
    exclusion.predicate = "unknown_predicate".into();
    rejects(
        &changed,
        "metadata differs from authenticated AST/profile reconstruction",
    )
}

#[test]
fn unknown_kind_and_wrong_kind_at_an_existing_span_are_rejected() -> Result<(), String> {
    for kind in ["unknown_kind", "while"] {
        let mut changed = fixture()?;
        let id = changed.branch("outer::nested")?.branch_id.clone();
        let nested = changed
            .catalog
            .branches
            .iter_mut()
            .find(|branch| branch.branch_id == id)
            .ok_or("nested missing")?;
        nested.edge.kind = kind.into();
        rejects(
            &changed,
            if kind == "unknown_kind" {
                "unknown branch kind"
            } else {
                "no exact AST kind/span site"
            },
        )?;
    }
    Ok(())
}
