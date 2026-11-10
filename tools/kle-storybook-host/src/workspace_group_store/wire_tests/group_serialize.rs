use super::super::{WorkspaceTabEntry, WorkspaceTabSessionV2};
use crate::TextTabGroup;
use std::collections::HashSet;

#[test]
fn group_serialization_matches_exact_five_key_literal() -> Result<(), serde_json::Error> {
    let raw = r#"{"id":"g","name":"","color_hex":"not-a-color","collapsed":false,"members":["b","a","b"]}"#;
    let group: TextTabGroup = serde_json::from_str(raw)?;
    assert_eq!(serde_json::to_string(&group)?, raw);
    Ok(())
}

#[test]
fn v2_serialize_roundtrip_preserves_vec_order_and_duplicates() -> Result<(), serde_json::Error> {
    let group: TextTabGroup =
        serde_json::from_str(r#"{"id":"g","name":"n","members":["b","a","b"]}"#)?;
    let session = WorkspaceTabSessionV2 {
        version: 2,
        tabs: vec![
            WorkspaceTabEntry {
                path: "A".into(),
                pinned: true,
            },
            WorkspaceTabEntry {
                path: "A".into(),
                pinned: false,
            },
        ],
        active_path: None,
        expanded_directories: HashSet::from(["d".to_owned()]),
        groups: vec![group.clone(), group],
    };
    let output = serde_json::to_string(&session)?;
    let decoded: WorkspaceTabSessionV2 = serde_json::from_str(&output)?;
    assert_eq!(decoded.tabs, session.tabs);
    assert_eq!(decoded.groups.len(), 2);
    assert_eq!(decoded.groups[0].members, vec!["b", "a", "b"]);
    assert_eq!(
        decoded.expanded_directories,
        HashSet::from(["d".to_owned()])
    );
    Ok(())
}
