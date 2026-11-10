use super::*;
use fixture::with_fixture;

#[test]
fn invalid_shapes_are_rejected_without_filesystem_or_error_slot_changes() -> TestResult {
    with_fixture(|fixture| {
        let settings_bytes = fs::read(&fixture.store.settings_path)?;
        let global_bytes = fs::read(&fixture.store.global_path)?;
        reject_shapes(fixture)?;
        assert_eq!(fs::read(&fixture.store.settings_path)?, settings_bytes);
        assert_eq!(fs::read(&fixture.store.global_path)?, global_bytes);
        assert!(!fixture.session_path().exists());
        assert_eq!(fixture.error.as_deref(), Some("prior settings failure"));
        Ok(())
    })
}

fn reject_shapes(fixture: &fixture::Fixture) -> TestResult {
    for raw in invalid_settings() {
        let value: Value = serde_json::from_str(raw)?;
        assert!(
            CallerOwnedDocuments::try_from_complete_documents(value, fixture.documents.global())
                .is_err()
        );
    }
    for raw in invalid_global() {
        let value: Value = serde_json::from_str(raw)?;
        assert!(
            CallerOwnedDocuments::try_from_complete_documents(fixture.documents.settings(), value)
                .is_err()
        );
    }
    Ok(())
}

fn invalid_settings() -> [&'static str; 12] {
    [
        "null",
        "[]",
        "{}",
        r#"{"workspace":null}"#,
        r#"{"workspace":{"open_tabs":[],"active_tab_idx":-1}}"#,
        r#"{"workspace":{"open_tabs":[],"active_tab_idx":"1"}}"#,
        r#"{"workspace":{"open_tabs":[],"active_tab_idx":1.5}}"#,
        r#"{"workspace":{"open_tabs":[1],"active_tab_idx":null}}"#,
        r#"{"workspace":{"open_tabs":null,"active_tab_idx":null}}"#,
        r#"{"workspace":{"open_tabs":[]}}"#,
        r#"{"workspace":{"active_tab_idx":null}}"#,
        r#"{"workspace":{"open_tabs":[],"active_tab_idx":18446744073709551616}}"#,
    ]
}

fn invalid_global() -> [&'static str; 6] {
    [
        "null",
        "[]",
        "{}",
        r#"{"persisted":[],"histories":null,"open_workspace_tabs":[],"active_workspace":null}"#,
        r#"{"persisted":[],"histories":[],"open_workspace_tabs":[null],"active_workspace":null}"#,
        r#"{"persisted":[],"histories":[],"open_workspace_tabs":[],"active_workspace":1}"#,
    ]
}

#[test]
fn explicit_missing_field_and_wrong_shape_have_distinct_errors() -> TestResult {
    with_fixture(|fixture| {
        let missing = CallerOwnedDocuments::try_from_complete_documents(
            serde_json::json!({}),
            fixture.documents.global(),
        );
        assert!(matches!(
            missing,
            Err(DocumentAdmissionError::MissingExplicitField {
                path: "settings.workspace"
            })
        ));
        let wrong = CallerOwnedDocuments::try_from_complete_documents(
            Value::Null,
            fixture.documents.global(),
        );
        assert!(matches!(
            wrong,
            Err(DocumentAdmissionError::InvalidShape {
                path: "settings",
                ..
            })
        ));
        Ok(())
    })
}

#[test]
fn caller_rejects_shape_valid_partial_by_full_existing_file_comparison() -> TestResult {
    with_fixture(|fixture| {
        let partial = serde_json::json!({"workspace":{"open_tabs":[],"active_tab_idx":null}});
        assert_ne!(partial, read_json(&fixture.store.settings_path)?);
        assert!(
            CallerOwnedDocuments::try_from_complete_documents(partial, fixture.documents.global())
                .is_ok()
        );
        assert_eq!(
            fs::read_to_string(&fixture.store.settings_path)?,
            literals::SETTINGS_BEFORE
        );
        assert!(!fixture.session_path().exists());
        Ok(())
    })
}
