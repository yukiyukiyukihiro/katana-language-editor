use super::super::{WorkspaceTabEntry, WorkspaceTabSessionV2};
use std::collections::HashSet;

#[test]
fn defaults_and_unknown_fields_are_accepted() -> Result<(), serde_json::Error> {
    let value: WorkspaceTabSessionV2 = serde_json::from_str(r#"{"version":7,"tabs":[]}"#)?;
    assert_eq!(value.version, 7);
    assert_eq!(value.active_path, None);
    assert!(value.expanded_directories.is_empty());
    assert!(value.groups.is_empty());
    Ok(())
}

#[test]
fn collections_preserve_vec_duplicates_and_set_semantics() -> Result<(), serde_json::Error> {
    let value: WorkspaceTabSessionV2 = serde_json::from_str(
        r#"{"version":2,"tabs":[{"path":"A","pinned":true},{"path":"A","pinned":false}],"active_path":"Katana://Guide","expanded_directories":["x","x"],"groups":[],"future":{"nested":[null]}}"#,
    )?;
    assert_eq!(value.tabs.len(), 2);
    assert_eq!(value.tabs[0].path, "A");
    assert!(!value.tabs[1].pinned);
    assert_eq!(value.active_path.as_deref(), Some("Katana://Guide"));
    assert_eq!(value.expanded_directories, HashSet::from(["x".to_owned()]));
    Ok(())
}

#[test]
fn required_v2_fields_are_rejected_when_missing() {
    for raw in [r#"{}"#, r#"{"version":2}"#, r#"{"tabs":[]}"#] {
        assert!(
            serde_json::from_str::<WorkspaceTabSessionV2>(raw).is_err(),
            "{raw}"
        );
    }
}

#[test]
fn duplicate_v2_fields_are_rejected_even_when_equal_or_null() {
    for raw in [
        r#"{"version":2,"version":2,"tabs":[]}"#,
        r#"{"version":2,"tabs":[],"tabs":[]}"#,
        r#"{"version":2,"tabs":[],"active_path":null,"active_path":null}"#,
        r#"{"version":2,"tabs":[],"expanded_directories":[],"expanded_directories":[]}"#,
        r#"{"version":2,"tabs":[],"groups":[],"groups":[]}"#,
    ] {
        assert!(
            serde_json::from_str::<WorkspaceTabSessionV2>(raw).is_err(),
            "{raw}"
        );
    }
}

#[test]
fn v2_and_tab_wrong_types_are_rejected() {
    for raw in [
        r#"{"version":-1,"tabs":[]}"#,
        r#"{"version":1.5,"tabs":[]}"#,
        r#"{"version":4294967296,"tabs":[]}"#,
        r#"{"version":"2","tabs":[]}"#,
        r#"{"version":2,"tabs":null}"#,
        r#"{"version":2,"tabs":[{"path":"A"}]}"#,
        r#"{"version":2,"tabs":[{"path":"A","pinned":null}]}"#,
        r#"{"version":2,"tabs":[{"path":1,"pinned":false}]}"#,
        r#"{"version":2,"tabs":[{"path":null,"pinned":false}]}"#,
        r#"{"version":2,"tabs":[{"path":"A","pinned":0}]}"#,
    ] {
        assert!(
            serde_json::from_str::<WorkspaceTabSessionV2>(raw).is_err(),
            "{raw}"
        );
    }
}

#[test]
fn tab_known_field_duplicates_and_optional_nulls_are_rejected() {
    for raw in [
        r#"{"version":2,"tabs":[{"path":"A","path":"A","pinned":false}]}"#,
        r#"{"version":2,"tabs":[{"path":"A","pinned":false,"pinned":false}]}"#,
        r#"{"version":2,"tabs":[],"active_path":1}"#,
        r#"{"version":2,"tabs":[],"expanded_directories":null}"#,
        r#"{"version":2,"tabs":[],"expanded_directories":[null]}"#,
        r#"{"version":2,"tabs":[],"groups":null}"#,
    ] {
        assert!(
            serde_json::from_str::<WorkspaceTabSessionV2>(raw).is_err(),
            "{raw}"
        );
    }
}

#[test]
fn tab_value_roundtrip() -> Result<(), serde_json::Error> {
    let entry = WorkspaceTabEntry {
        path: "A".into(),
        pinned: true,
    };
    let encoded = serde_json::to_string(&entry)?;
    let decoded: WorkspaceTabEntry = serde_json::from_str(&encoded)?;
    assert_eq!(decoded, entry);
    Ok(())
}
