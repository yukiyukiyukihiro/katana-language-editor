use super::*;

#[test]
fn source_inventory_entrypoint_remains_test_only() {
    let _ = SourceInventoryAudit::validate as fn() -> Result<(), String>;
}

#[test]
fn source_inventory_feature_ids_match_the_26_row_matrix() -> Result<(), String> {
    let matrix_feature_ids = collect_matrix_feature_ids();
    let documented_feature_ids =
        SourceInventoryDocument::parse_source_inventory_feature_ids(AUDIT_DOCUMENT)?;
    assert_eq!(matrix_feature_ids.len(), matrix::REQUIRED_FEATURE_COUNT);
    SourceInventoryFeatureMap::validate_feature_id_sets(
        &matrix_feature_ids,
        &documented_feature_ids,
    )
}

#[test]
fn source_inventory_rejects_a_documented_id_missing_from_the_matrix() -> Result<(), String> {
    let mut matrix_feature_ids = collect_matrix_feature_ids();
    matrix_feature_ids.remove("text-surface");
    let documented_feature_ids =
        SourceInventoryDocument::parse_source_inventory_feature_ids(AUDIT_DOCUMENT)?;
    let error = SourceInventoryFeatureMap::validate_feature_id_sets(
        &matrix_feature_ids,
        &documented_feature_ids,
    )
    .err()
    .ok_or_else(|| "source inventory mismatch was accepted".to_string())?;
    assert!(error.contains("source inventory feature-id section contains unknown id text-surface"));
    Ok(())
}

#[test]
fn source_inventory_rejects_missing_required_source_in_synthetic_inventory() -> Result<(), String> {
    let expected_inventory = HashMap::from([
        ("required.rs".to_string(), Vec::new()),
        ("decisive.rs".to_string(), Vec::new()),
    ]);
    let documented_inventory =
        HashMap::from([("required.rs".to_string(), SourceInventoryRow::default())]);
    let error = validate_inventory_scope(&expected_inventory, &documented_inventory)
        .err()
        .ok_or_else(|| "an undocumented required source was accepted".to_string())?;
    assert!(error.contains("missing source inventory row for required file"));
    Ok(())
}

#[test]
fn source_inventory_rejects_the_nonexistent_adapter_when_documented_as_evidence()
-> Result<(), String> {
    let expected_inventory = HashMap::from([("actual.rs".to_string(), Vec::new())]);
    let documented_inventory = HashMap::from([
        ("actual.rs".to_string(), SourceInventoryRow::default()),
        (
            "crates/katana-ui/tests/integration/editor/kle_downstream_adapter.rs".to_string(),
            SourceInventoryRow::default(),
        ),
    ]);
    let error = validate_inventory_scope(&expected_inventory, &documented_inventory)
        .err()
        .ok_or_else(|| "an undocumented source was accepted as parity evidence".to_string())?;
    assert!(error.contains("source inventory contains unknown file outside required scope"));
    Ok(())
}
