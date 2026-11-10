#[path = "wire_colors.rs"]
mod colors;
#[path = "wire_errors.rs"]
mod errors;

use super::preparation::value;
use crate::{TextTabGroup, TextTabGroups, text_document_registry::tests::TestResult};

#[test]
fn serialize_raw_exact_five_keys_in_order_independent_of_roundtrip() -> TestResult {
    let group = value("g", "", "not-a-color", false, &["b", "a", "b"]);
    let expected = r##"{"id":"g","name":"","color_hex":"not-a-color","collapsed":false,"members":["b","a","b"]}"##;
    assert_eq!(serde_json::to_string(&group)?, expected);
    Ok(())
}

#[test]
fn roundtrip_preserves_all_five_fields_and_snapshot_vec_order_duplicates() -> TestResult {
    let expected = vec![
        value("", "", "", true, &["", "b", "b"]),
        value("", "Demo", " raw ", false, &[]),
    ];
    let raw = serde_json::to_string(&expected)?;
    let restored: Vec<TextTabGroup> = serde_json::from_str(&raw)?;
    let groups = TextTabGroups::new(restored);
    assert_eq!(groups.groups(), expected);
    Ok(())
}

#[test]
fn required_empty_and_duplicate_member_strings_are_not_normalized() -> TestResult {
    let raw = r#"{"id":"","name":"","members":["","b","a","b"],"collapsed":true,"color_hex":""}"#;
    let group: TextTabGroup = serde_json::from_str(raw)?;
    assert_eq!(group, value("", "", "", true, &["", "b", "a", "b"]));
    Ok(())
}

#[test]
fn collapsed_absent_false_true_and_unknown_arbitrary_values() -> TestResult {
    for (suffix, collapsed) in [
        ("", false),
        (",\"collapsed\":false", false),
        (",\"collapsed\":true", true),
    ] {
        for unknown in [
            "null",
            "123",
            "false",
            r#""text""#,
            "[1,null,{}]",
            r#"{"x":[true]}"#,
        ] {
            let raw =
                format!(r#"{{"id":"i","name":"n","members":[],"unknown":{unknown}{suffix}}}"#);
            let group: TextTabGroup = serde_json::from_str(&raw)?;
            assert_eq!(group, value("i", "n", "#4A90D9", collapsed, &[]));
        }
    }
    let repeated = r#"{"id":"i","name":"n","members":[],"unknown":null,"unknown":{}}"#;
    assert_eq!(
        serde_json::from_str::<TextTabGroup>(repeated)?,
        value("i", "n", "#4A90D9", false, &[])
    );
    Ok(())
}
