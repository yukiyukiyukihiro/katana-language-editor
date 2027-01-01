use super::FixtureBuilder;
use crate::source_closure::kle_release_evidence_integrity::parse_and_validate_integrity;

#[test]
fn auxiliary_functional_index_cannot_be_release_evidence() -> Result<(), String> {
    let root = FixtureBuilder::root()?;
    let pairs = ["original", "selected", "preedit", "commit", "resize"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            serde_json::json!({
                "semantic_stage": name, "input_stage": format!("input-{index}"),
                "settled_stage": format!("settled-{index}"), "dimensions": [1, 1]
            })
        })
        .collect::<Vec<_>>();
    let index = serde_json::json!({
        "schema": "kle.functional-stage-index.v1",
        "input_origin": "synthetic_raw_input", "stage_pairs": pairs
    });
    let bytes = serde_json::to_vec(&index).map_err(|error| error.to_string())?;
    let error = parse_and_validate_integrity(root.path(), &bytes)
        .err()
        .ok_or("auxiliary index was accepted as release evidence")?;
    assert!(error.contains("invalid KLE release evidence"), "{error}");
    assert!(error.contains("schema"), "{error}");
    Ok(())
}
