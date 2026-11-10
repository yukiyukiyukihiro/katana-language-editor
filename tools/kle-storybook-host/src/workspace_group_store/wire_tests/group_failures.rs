use super::super::WorkspaceTabSessionV2;
use crate::TextTabGroup;

fn group(raw: &str) -> Result<TextTabGroup, serde_json::Error> {
    serde_json::from_str(raw)
}

fn nested(raw: &str) -> Result<WorkspaceTabSessionV2, serde_json::Error> {
    serde_json::from_str(&format!(r#"{{"version":2,"tabs":[],"groups":[{raw}]}}"#))
}

#[test]
fn required_and_wrong_typed_group_fields_fail_direct_and_nested() {
    for raw in [
        r#"{}"#,
        r#"{"name":"n","members":[]}"#,
        r#"{"id":"i","members":[]}"#,
        r#"{"id":"i","name":"n"}"#,
        r#"{"id":null,"name":"n","members":[]}"#,
        r#"{"id":1,"name":"n","members":[]}"#,
        r#"{"id":false,"name":"n","members":[]}"#,
        r#"{"id":"i","name":null,"members":[]}"#,
        r#"{"id":"i","name":7,"members":[]}"#,
        r#"{"id":"i","name":"n","members":null}"#,
        r#"{"id":"i","name":"n","members":"x"}"#,
        r#"{"id":"i","name":"n","members":{}}"#,
        r#"{"id":"i","name":"n","members":[null]}"#,
        r#"{"id":"i","name":"n","members":[1]}"#,
    ] {
        assert!(group(raw).is_err(), "{raw}");
        assert!(nested(raw).is_err(), "{raw}");
    }
}

#[test]
fn invalid_optional_group_values_cannot_be_hidden_by_other_fields() {
    for raw in [
        r#"{"id":"i","name":"n","members":[],"collapsed":null}"#,
        r#"{"id":"i","name":"n","members":[],"collapsed":"false"}"#,
        r#"{"id":"i","name":"n","members":[],"collapsed":0}"#,
        r#"{"id":"i","name":"n","members":[],"color_hex":123,"color":"Red"}"#,
        r#"{"id":"i","name":"n","members":[],"color_hex":false,"color":"Blue"}"#,
        r#"{"id":"i","name":"n","members":[],"color_hex":{}}"#,
        r#"{"id":"i","name":"n","members":[],"color":123,"color_hex":"valid"}"#,
        r#"{"id":"i","name":"n","members":[],"color":[]}"#,
    ] {
        assert!(group(raw).is_err(), "{raw}");
        assert!(nested(raw).is_err(), "{raw}");
    }
}

#[test]
fn every_group_known_key_duplicate_fails_and_unknown_duplicate_is_ignored() {
    for raw in [
        r#"{"id":"i","id":"i","name":"n","members":[]}"#,
        r#"{"id":"i","name":"n","name":"n","members":[]}"#,
        r#"{"id":"i","name":"n","members":[],"members":[]}"#,
        r#"{"id":"i","name":"n","members":[],"collapsed":false,"collapsed":false}"#,
        r#"{"id":"i","name":"n","members":[],"color_hex":"c","color_hex":"c"}"#,
        r#"{"id":"i","name":"n","members":[],"color_hex":null,"color_hex":null}"#,
        r#"{"id":"i","name":"n","members":[],"color":"Blue","color":"Blue"}"#,
        r#"{"id":"i","name":"n","members":[],"color":null,"color":null}"#,
    ] {
        assert!(group(raw).is_err(), "{raw}");
        assert!(nested(raw).is_err(), "{raw}");
    }
    let unknown = r#"{"id":"i","name":"n","members":[],"x":{"a":null},"x":false}"#;
    assert!(group(unknown).is_ok());
    assert!(nested(unknown).is_ok());
}
