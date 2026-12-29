use super::*;

#[test]
fn parse_backticked_tokens_works() {
    let values = parse_backticked_tokens("`test_a`, `test_b` and `test_c`");
    assert_eq!(values, vec!["test_a", "test_b", "test_c"]);
}

#[test]
fn parse_source_inventory_requires_data() -> Result<(), String> {
    let doc = "## Source Inventory Feature IDs\n- `text-editing`\n\n## Source Inventory\n| File | Requirement rows | Integration function(s) | Notes |\n| --- | --- | --- | --- |\n| `a.rs` | `text-editing` | `test_a` | ok |\n";
    let ids = SourceInventoryDocument::parse_source_inventory_feature_ids(doc)?;
    let parsed = SourceInventoryDocument::parse_source_inventory(doc, Path::new("/"), &ids)?;
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed["a.rs"].integration_functions, ["test_a".to_string()]);
    assert_eq!(parsed["a.rs"].feature_ids, ["text-editing".to_string()]);
    Ok(())
}

#[test]
fn parse_source_inventory_rejects_unknown_feature_mapping() -> Result<(), String> {
    let matrix_ids: HashSet<String> = ["text-editing"].into_iter().map(String::from).collect();
    let doc = "## Source Inventory Feature IDs\n- `text-editing`\n\n## Source Inventory\n| File | Requirement rows | Integration function(s) | Notes |\n| --- | --- | --- | --- |\n| `a.rs` | `unknown-id` | `test_a` | ok |\n";
    let error =
        match SourceInventoryDocument::parse_source_inventory(doc, Path::new("/"), &matrix_ids) {
            Ok(_) => return Err("unknown feature mapping should fail".to_string()),
            Err(error) => error,
        };
    assert!(
        error.contains("mapped requirement rows contain undefined feature id 'unknown-id' in a.rs")
    );
    Ok(())
}
