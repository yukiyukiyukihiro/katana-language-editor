use super::*;

#[test]
fn diagnostic_rejects_unknown_fields() {
    let result = serde_json::from_value::<Diagnostic>(
        serde_json::json!({"schema":DIAGNOSTIC_SCHEMA,"active":null,"active_before":"x","applied_once":true,"case_id":"close-all","input_origin":INPUT_ORIGIN,"queued_scope":"close-all","remaining_order":[],"source_files_unchanged":true,"unexpected":true}),
    );
    assert!(result.is_err());
}

#[test]
fn path_matching_is_full_identity_after_slash_normalization() -> Result<(), String> {
    let value = serde_json::json!({
        "version": 2,
        "tabs": [{"path": r"C:\temp\second.md", "pinned": false}],
        "active_path": r"C:\temp\second.md",
        "expanded_directories": [],
        "groups": []
    });
    let workspace: Workspace = serde_json::from_value(value).map_err(|err| err.to_string())?;
    assert_eq!(workspace.path("second.md")?, r"C:\temp\second.md");
    assert!(workspace.path("other.md").is_err());
    Ok(())
}

#[test]
fn diagnostic_cannot_redefine_which_tabs_survive() {
    let diagnostic = Diagnostic {
        schema: DIAGNOSTIC_SCHEMA.into(),
        active: Some("second.md".into()),
        active_before: "second.md".into(),
        applied_once: true,
        case_id: "close-right".into(),
        input_origin: INPUT_ORIGIN.into(),
        queued_scope: "close-right".into(),
        remaining_order: vec!["second.md".into(), "document.md".into()],
        source_files_unchanged: true,
    };
    assert_eq!(
        check_diagnostic(&diagnostic, Case::Right),
        Err("bulk-close diagnostic result differs from the expected operation".into())
    );
}
