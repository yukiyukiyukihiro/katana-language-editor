use super::*;

pub(super) fn assert_missing_source_classification_rejected()
-> Result<(), Box<dyn std::error::Error>> {
    let mut missing: serde_json::Value = serde_json::from_str(VALID)?;
    missing["entries"]
        .as_array_mut()
        .ok_or("entries must be an array")?
        .retain(|entry| entry["short_reference"] != "ui.rs");
    assert!(matches!(
        RequirementSourceAliasLedger::validate_coverage(
            REQUIREMENTS,
            UNIVERSE,
            MANIFEST,
            &serde_json::to_string(&missing)?,
        ),
        Err(error) if error.contains("unclassified requirement source: editor.one:ui.rs")
    ));
    Ok(())
}
pub(super) fn assert_omitted_source_root_rejected() {
    let direct_universe = "crates/katana-ui/src/views/panels/editor/text_edit.rs\ncrates/katana-ui/src/views/panels/editor/ui.rs\n";
    let omitted_root = MANIFEST.replace(
        "crates/katana-ui/src/views/panels/editor",
        "crates/katana-ui/src/views/panels/problems",
    );
    assert!(matches!(
        RequirementSourceAliasLedger::validate_coverage(
            REQUIREMENTS,
            direct_universe,
            &omitted_root,
            VALID,
        ),
        Err(error) if error.contains("absent from source-root manifest")
    ));
}
pub(super) fn assert_checked_in_entry_endpoints(entries: &[AliasEntry]) {
    assert_eq!(
        entries.first(),
        Some(&AliasEntry {
            requirement_id: "clipboard.text-copy-empty-selection".into(),
            short_reference: "text_edit.rs".into(),
            source_path: "crates/katana-ui/src/views/panels/editor/text_edit.rs".into(),
        })
    );
    assert_eq!(
        entries.last(),
        Some(&AliasEntry {
            requirement_id: "toolbar.viewport-clamp".into(),
            short_reference: "toolbar_popup.rs".into(),
            source_path: "crates/katana-ui/src/views/panels/editor/toolbar_popup.rs".into(),
        })
    );
}
pub(super) fn assert_alias_entries_sorted(entries: &[AliasEntry]) {
    assert!(entries.windows(2).all(|window| {
        (
            &window[0].requirement_id,
            &window[0].short_reference,
            &window[0].source_path,
        ) <= (
            &window[1].requirement_id,
            &window[1].short_reference,
            &window[1].source_path,
        )
    }));
}
pub(super) fn fixture_with_external_reference() -> Result<serde_json::Value, serde_json::Error> {
    let mut input: serde_json::Value = serde_json::from_str(VALID)?;
    input["non_katana_references"] = serde_json::json!([{
        "requirement_id": "editor.one",
        "short_reference": "external.rs",
        "owner": "KUC",
        "reason": "owned outside KatanA"
    }]);
    Ok(input)
}
pub(super) fn fixture_validated_entries(
    requirements: &str,
    input: &serde_json::Value,
) -> Result<Vec<AliasEntry>, Box<dyn std::error::Error>> {
    RequirementSourceAliasLedger::validated_entries(
        requirements,
        UNIVERSE,
        MANIFEST,
        &serde_json::to_string(&input)?,
    )
    .map_err(|error| Box::<dyn std::error::Error>::from(std::io::Error::other(error)))
}
pub(super) fn assert_fixture_alias_results(
    entries: &[AliasEntry],
    original_entries: &[AliasEntry],
) {
    assert_eq!(entries, original_entries);
    assert_eq!(entries.len(), 2);
    assert!(
        entries
            .iter()
            .all(|entry| entry.short_reference != "external.rs")
    );
    assert!(entries.windows(2).all(|window| {
        (
            &window[0].requirement_id,
            &window[0].short_reference,
            &window[0].source_path,
        ) <= (
            &window[1].requirement_id,
            &window[1].short_reference,
            &window[1].source_path,
        )
    }));
}
pub(super) fn assert_duplicate_alias_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let mut duplicate: serde_json::Value = serde_json::from_str(VALID)?;
    let first_entry = duplicate["entries"]
        .as_array()
        .and_then(|entries| entries.first())
        .cloned()
        .ok_or("first entry missing")?;
    duplicate["entries"]
        .as_array_mut()
        .ok_or("entries must be an array")?
        .push(first_entry.clone());
    assert!(matches!(
        RequirementSourceAliasLedger::validate_coverage(
            REQUIREMENTS,
            UNIVERSE,
            MANIFEST,
            &serde_json::to_string(&duplicate)?,
        ),
        Err(error) if error.contains("duplicate alias classification")
    ));
    Ok(())
}
pub(super) fn assert_cross_collection_alias_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let mut cross_collection_duplicate: serde_json::Value = serde_json::from_str(VALID)?;
    cross_collection_duplicate["non_katana_references"] = serde_json::json!([{
        "requirement_id": "editor.one",
        "short_reference": "text_edit.rs",
        "owner": "KUC",
        "reason": "test"
    }]);
    assert!(matches!(
        RequirementSourceAliasLedger::validate_coverage(
            REQUIREMENTS,
            UNIVERSE,
            MANIFEST,
            &serde_json::to_string(&cross_collection_duplicate)?,
        ),
        Err(error) if error.contains("duplicate alias classification")
    ));
    Ok(())
}
