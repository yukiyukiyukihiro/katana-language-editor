use super::*;

#[test]
fn branch_catalog_source_errors_identify_the_edge_and_span() -> TestResult {
    let (mut state, _discovered, root) = scan_source_fixture(
        "branch-catalog-source-error-context",
        &[("src/lib.rs", "fn run(value: bool) { if value {} }")],
        "src/lib.rs",
    )?;
    let edge = state
        .edges
        .iter_mut()
        .find(|edge| edge.kind == "if")
        .ok_or_else(|| test_error("if branch edge missing from source-error fixture"))?;
    edge.span = "katana:src/lib.rs:1:999-1:999".to_string();

    let error = crate::source_closure::branch_catalog::materialize_branch_catalog(
        test_manifest_root(),
        &state,
        &test_profiles(),
        &root,
    )
    .err()
    .ok_or_else(|| test_error("invalid branch span unexpectedly materialized"))?;
    assert_branch_source_error_context(&error);
    cleanup_dir(root)?;
    Ok(())
}

fn assert_branch_source_error_context(error: &str) {
    for expected in [
        "branch catalog source extraction failed",
        "file=src/lib.rs",
        "edge_id=edge:",
        "kind=if",
        "span=katana:src/lib.rs:1:999-1:999",
    ] {
        assert!(error.contains(expected), "missing {expected}: {error}");
    }
}
