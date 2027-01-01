use super::super::WorkspaceTabSessionV2;
use crate::TextTabGroup;

fn group(raw: &str) -> Result<TextTabGroup, serde_json::Error> {
    serde_json::from_str(raw)
}

fn nested(raw: &str) -> Result<WorkspaceTabSessionV2, serde_json::Error> {
    serde_json::from_str(&format!(r#"{{"version":2,"tabs":[],"groups":[{raw}]}}"#))
}

#[test]
fn group_fallback_precedence_and_unknown_fields_match_nested_wire() -> Result<(), serde_json::Error>
{
    for (raw, color) in [
        (r#"{"id":"i","name":"n","members":[]}"#, "#4A90D9"),
        (
            r#"{"id":"i","name":"n","members":[],"color_hex":null,"color":null}"#,
            "#4A90D9",
        ),
        (
            r#"{"id":"i","name":"n","members":[],"color_hex":"arbitrary","color":"Red"}"#,
            "#D94A4A",
        ),
        (
            r#"{"id":"i","name":"n","members":[],"color_hex":"arbitrary","color":"red"}"#,
            "arbitrary",
        ),
        (
            r#"{"id":"i","name":"n","members":[],"unknown":{"deep":[null,1]}}"#,
            "#4A90D9",
        ),
    ] {
        let direct = group(raw)?;
        assert_eq!(direct.color_hex, color);
        assert_eq!(nested(raw)?.groups, vec![direct]);
    }
    Ok(())
}

#[test]
fn all_legacy_colors_override_missing_null_and_explicit_hex() -> Result<(), serde_json::Error> {
    for (legacy, hex) in [
        ("Blue", "#4A90D9"),
        ("Red", "#D94A4A"),
        ("Green", "#4AD97A"),
        ("Yellow", "#D9A04A"),
        ("Purple", "#9B59B6"),
        ("Gold", "#F1C40F"),
        ("Teal", "#1ABC9C"),
        ("Grey", "#95A5A6"),
        ("Gray", "#95A5A6"),
    ] {
        for suffix in ["", ",\"color_hex\":null", ",\"color_hex\":\"arbitrary\""] {
            let raw = format!(r#"{{"id":"i","name":"n","members":[],"color":"{legacy}"{suffix}}}"#);
            let expected = group(&raw)?;
            assert_eq!(expected.color_hex, hex);
            assert_eq!(nested(&raw)?.groups, vec![expected]);
        }
    }
    Ok(())
}

#[test]
fn unknown_empty_case_and_whitespace_legacy_keep_hex_default() -> Result<(), serde_json::Error> {
    for (legacy, suffix, expected_hex) in [
        ("unknown", ",\"color_hex\":\"x\"", "x"),
        ("", ",\"color_hex\":\"x\"", "x"),
        ("blue", ",\"color_hex\":\"x\"", "x"),
        (" Blue", ",\"color_hex\":\"x\"", "x"),
        ("Blue ", ",\"color_hex\":\"x\"", "x"),
        ("unknown", "", "#4A90D9"),
    ] {
        let raw = format!(r#"{{"id":"i","name":"n","members":[],"color":"{legacy}"{suffix}}}"#);
        let direct = group(&raw)?;
        assert_eq!(direct.color_hex, expected_hex);
        assert_eq!(nested(&raw)?.groups, vec![direct]);
    }
    Ok(())
}
