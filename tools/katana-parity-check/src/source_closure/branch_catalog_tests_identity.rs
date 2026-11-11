use super::{TestResult, catalog_bytes_for_source, catalog_for_source, test_error};

#[test]
fn branch_catalog_bytes_are_stable_for_identical_source_facts() -> TestResult {
    let first = catalog_bytes_for_source(
        "branch-stability-a",
        "fn run(value: bool) { if value { } match value { true => {}, false => {} } }",
    )?;
    let second = catalog_bytes_for_source(
        "branch-stability-b",
        "fn run(value: bool) { if value { } match value { true => {}, false => {} } }",
    )?;
    assert_eq!(first, second);
    Ok(())
}

#[test]
fn branch_catalog_id_and_artifact_change_when_branch_syntax_changes() -> TestResult {
    let first = catalog_for_source(
        "branch-syntax-a",
        "fn run(value: bool) { if value { } match value { true => {}, false => {} } }",
    )?;
    let second = catalog_for_source(
        "branch-syntax-b",
        "fn run(value: bool) { if !value { } match value { true => {}, false => {} } }",
    )?;
    let first_if = first
        .branches
        .iter()
        .find(|branch| branch.kind == "if")
        .ok_or_else(|| test_error("if branch missing from first catalog"))?;
    let second_if = second
        .branches
        .iter()
        .find(|branch| branch.kind == "if")
        .ok_or_else(|| test_error("if branch missing from second catalog"))?;

    assert_ne!(first_if.branch_id, second_if.branch_id);
    assert_ne!(
        serde_json::to_vec_pretty(&first)?,
        serde_json::to_vec_pretty(&second)?
    );
    Ok(())
}

#[test]
fn branch_catalog_id_and_artifact_change_when_source_span_changes() -> TestResult {
    let first = catalog_for_source(
        "branch-span-a",
        "fn run(value: bool) { if value { } match value { true => {}, false => {} } }",
    )?;
    let second = catalog_for_source(
        "branch-span-b",
        "\nfn run(value: bool) { if value { } match value { true => {}, false => {} } }",
    )?;
    let first_if = first
        .branches
        .iter()
        .find(|branch| branch.kind == "if")
        .ok_or_else(|| test_error("if branch missing from first catalog"))?;
    let second_if = second
        .branches
        .iter()
        .find(|branch| branch.kind == "if")
        .ok_or_else(|| test_error("if branch missing from second catalog"))?;

    assert_ne!(first_if.branch_id, second_if.branch_id);
    assert_ne!(
        serde_json::to_vec_pretty(&first)?,
        serde_json::to_vec_pretty(&second)?
    );
    Ok(())
}
