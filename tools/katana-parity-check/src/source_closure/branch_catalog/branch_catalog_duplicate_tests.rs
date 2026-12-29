use super::*;

#[test]
fn branch_catalog_keeps_duplicate_source_spans_as_individual_unclassified_candidates() -> TestResult
{
    let catalog = catalog_for_source(
        "branch-catalog-duplicate-spans",
        "fn run(value: bool) { if value {} if value {} }",
    )?;
    let conditions = catalog
        .branches
        .iter()
        .filter(|branch| branch.kind == "if" && branch.condition == "value")
        .collect::<Vec<_>>();

    assert_eq!(conditions.len(), 2);
    assert_ne!(conditions[0].branch_id, conditions[1].branch_id);
    assert!(
        conditions
            .iter()
            .all(|branch| catalog.unclassified_branch_ids.contains(&branch.branch_id))
    );
    Ok(())
}
