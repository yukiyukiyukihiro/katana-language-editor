use super::value;
use crate::{TextTabGroup, text_document_registry::tests::TestResult};

#[test]
fn all_nine_legacy_spellings_override_absent_null_and_arbitrary_hex() -> TestResult {
    for (color, hex) in [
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
            let raw =
                format!(r#"{{"id":"i","name":"n","members":["b","b"],"color":"{color}"{suffix}}}"#);
            assert_eq!(
                serde_json::from_str::<TextTabGroup>(&raw)?,
                value("i", "n", hex, false, &["b", "b"])
            );
        }
    }
    Ok(())
}

#[test]
fn absent_null_unknown_empty_case_and_whitespace_legacy_keep_initial_hex() -> TestResult {
    let legacy = [
        "",
        ",\"color\":null",
        ",\"color\":\"unknown\"",
        ",\"color\":\"\"",
        ",\"color\":\"blue\"",
        ",\"color\":\" Blue\"",
        ",\"color\":\"Blue \"",
    ];
    let hexes = [
        ("", "#4A90D9"),
        (",\"color_hex\":null", "#4A90D9"),
        (",\"color_hex\":\"explicit\"", "explicit"),
        (",\"color_hex\":\"\"", ""),
    ];
    for color in legacy {
        for (hex, expected) in hexes {
            let raw = format!(r#"{{"id":"i","name":"n","members":[]{color}{hex}}}"#);
            assert_eq!(
                serde_json::from_str::<TextTabGroup>(&raw)?,
                value("i", "n", expected, false, &[])
            );
        }
    }
    Ok(())
}
