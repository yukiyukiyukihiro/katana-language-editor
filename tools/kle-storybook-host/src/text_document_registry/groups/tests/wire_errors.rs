use crate::TextTabGroup;

#[test]
fn required_fields_missing_null_or_wrong_type_are_errors() {
    for raw in [
        r#"{}"#,
        r#"{"name":"n","members":[]}"#,
        r#"{"id":"i","members":[]}"#,
        r#"{"id":"i","name":"n"}"#,
        r#"{"id":null,"name":"n","members":[]}"#,
        r#"{"id":"i","name":null,"members":[]}"#,
        r#"{"id":"i","name":"n","members":null}"#,
        r#"{"id":1,"name":"n","members":[]}"#,
        r#"{"id":"i","name":false,"members":[]}"#,
        r#"{"id":"i","name":"n","members":"a"}"#,
        r#"{"id":"i","name":"n","members":{}}"#,
        r#"{"id":"i","name":"n","members":[null]}"#,
        r#"{"id":"i","name":"n","members":[1]}"#,
    ] {
        assert!(serde_json::from_str::<TextTabGroup>(raw).is_err(), "{raw}");
    }
}

#[test]
fn optional_wrong_types_cannot_be_hidden_by_other_valid_color() {
    for suffix in [
        r#""color_hex":123,"color":"Red""#,
        r##""color":123,"color_hex":"#4A90D9""##,
        r#""color_hex":false,"color":"Blue""#,
        r#""color":[],"color_hex":"valid""#,
        r#""color_hex":{},"color":"Green""#,
        r#""collapsed":null"#,
        r#""collapsed":"false""#,
        r#""collapsed":0"#,
    ] {
        let raw = format!(r#"{{"id":"i","name":"n","members":[],{suffix}}}"#);
        assert!(serde_json::from_str::<TextTabGroup>(&raw).is_err(), "{raw}");
    }
}

#[test]
fn every_known_key_duplicate_is_error_even_equal_or_null() {
    for (field, value) in [
        ("id", r#""i""#),
        ("name", r#""n""#),
        ("members", "[]"),
        ("collapsed", "false"),
        ("color_hex", r#""c""#),
        ("color", r#""Blue""#),
        ("color_hex", "null"),
        ("color", "null"),
    ] {
        let raw = duplicate(field, value);
        assert!(serde_json::from_str::<TextTabGroup>(&raw).is_err(), "{raw}");
    }
}

fn duplicate(field: &str, value: &str) -> String {
    let required = match field {
        "id" => r#""name":"n","members":[]"#,
        "name" => r#""id":"i","members":[]"#,
        "members" => r#""id":"i","name":"n""#,
        _ => r#""id":"i","name":"n","members":[]"#,
    };
    format!(r#"{{{required},"{field}":{value},"{field}":{value}}}"#)
}
