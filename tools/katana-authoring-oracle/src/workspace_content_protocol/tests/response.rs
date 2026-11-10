use serde_json::json;

use super::{TestResult, response};
use crate::workspace_content_protocol::{
    dto::{Response, Role, Status, Unreadable},
    stdio::write_response,
};

#[test]
fn writes_exact_response_fields_and_hit_fields() -> TestResult {
    let original = response();
    let mut bytes = Vec::new();
    write_response(&mut bytes, &original, Role::Consumer)?;
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&bytes)?,
        json!({
            "schema": original.schema,
            "role": "consumer",
            "status": "ok",
            "hits": [{
                "relative_path": "nested/one.md", "line_index": 0,
                "start_byte": 0, "end_byte": 6, "snippet": "needle",
            }],
            "unreadable": [],
        })
    );
    Ok(())
}

#[test]
fn rejects_schema_and_role_mismatch_without_output() {
    let mut value = response();
    let mut bytes = Vec::new();
    assert!(write_response(&mut bytes, &value, Role::Reference).is_err());
    value.schema = "wrong".to_owned();
    assert!(write_response(&mut bytes, &value, Role::Consumer).is_err());
    assert!(bytes.is_empty());
}

#[test]
fn accepts_empty_consumer_invalid_regex_and_reference_ok() -> TestResult {
    let mut value = response();
    value.hits.clear();
    value.status = Status::InvalidRegex;
    let mut bytes = Vec::new();
    write_response(&mut bytes, &value, Role::Consumer)?;
    let decoded: Response = serde_json::from_slice(&bytes)?;
    assert_eq!(decoded.status, Status::InvalidRegex);
    value.role = Role::Reference;
    value.status = Status::Ok;
    write_response(Vec::new(), &value, Role::Reference)?;
    Ok(())
}

#[test]
fn rejects_reference_invalid_regex_and_unreadable() {
    let mut value = response();
    value.role = Role::Reference;
    value.hits.clear();
    value.status = Status::InvalidRegex;
    assert!(value.validate(Role::Reference).is_err());
    value.status = Status::Ok;
    value.unreadable.push(Unreadable {
        relative_path: "missing.md".to_owned(),
        error_kind: "NotFound".to_owned(),
    });
    assert!(value.validate(Role::Reference).is_err());
}

#[test]
fn rejects_nonempty_invalid_regex_hits_and_diagnostics() {
    let mut value = response();
    value.status = Status::InvalidRegex;
    assert!(value.validate(Role::Consumer).is_err());
    value.hits.clear();
    value.unreadable.push(Unreadable {
        relative_path: "missing.md".to_owned(),
        error_kind: "NotFound".to_owned(),
    });
    assert!(value.validate(Role::Consumer).is_err());
}

#[test]
fn preserves_unreadable_debug_kind_and_exact_fields() -> TestResult {
    let mut value = response();
    value.unreadable.push(Unreadable {
        relative_path: "missing.md".to_owned(),
        error_kind: format!("{:?}", std::io::ErrorKind::NotFound),
    });
    let mut bytes = Vec::new();
    write_response(&mut bytes, &value, Role::Consumer)?;
    let decoded: serde_json::Value = serde_json::from_slice(&bytes)?;
    assert_eq!(
        decoded["unreadable"],
        json!([
            {"relative_path": "missing.md", "error_kind": "NotFound"},
        ])
    );
    Ok(())
}

#[test]
fn accepts_unicode_vs16_byte_boundaries_without_normalization() -> TestResult {
    let mut value = response();
    let hit = value.hits.first_mut().ok_or("test hit required")?;
    hit.snippet = "日本語⭐\u{fe0f} needle".to_owned();
    hit.relative_path = "日本語/⭐\u{fe0f}.md".to_owned();
    hit.line_index = usize::MAX;
    hit.start_byte = 12;
    hit.end_byte = 15;
    value.validate(Role::Consumer)?;
    let mut bytes = Vec::new();
    write_response(&mut bytes, &value, Role::Consumer)?;
    let decoded: Response = serde_json::from_slice(&bytes)?;
    let hit = decoded.hits.first().ok_or("decoded hit required")?;
    assert_eq!(&hit.snippet[hit.start_byte..hit.end_byte], "\u{fe0f}");
    assert_eq!(hit.line_index, usize::MAX);
    Ok(())
}

#[test]
fn rejects_reversed_out_of_bounds_or_split_utf8_ranges() -> TestResult {
    for (start, end) in [(3, 2), (0, 7), (usize::MAX, usize::MAX), (1, 3), (0, 1)] {
        let mut value = response();
        let hit = value.hits.first_mut().ok_or("test hit required")?;
        hit.snippet = "⭐\u{fe0f}".to_owned();
        hit.start_byte = start;
        hit.end_byte = end;
        assert!(value.validate(Role::Consumer).is_err());
    }
    Ok(())
}

#[test]
fn accepts_zero_width_and_empty_snippet_bounds() -> TestResult {
    let mut value = response();
    let hit = value.hits.first_mut().ok_or("test hit required")?;
    hit.snippet.clear();
    hit.start_byte = 0;
    hit.end_byte = 0;
    value.validate(Role::Consumer)?;
    Ok(())
}

#[test]
fn rejects_unsafe_result_and_diagnostic_paths() -> TestResult {
    let mut value = response();
    value
        .hits
        .first_mut()
        .ok_or("test hit required")?
        .relative_path = "a/./b.md".to_owned();
    assert!(value.validate(Role::Consumer).is_err());
    value.hits.clear();
    value.unreadable.push(Unreadable {
        relative_path: "../missing.md".to_owned(),
        error_kind: "NotFound".to_owned(),
    });
    assert!(value.validate(Role::Consumer).is_err());
    Ok(())
}

#[test]
fn rejects_all_ascii_controls_in_hit_and_unreadable_paths() -> TestResult {
    for byte in 0_u8..32 {
        let invalid = format!("nested/{}one.md", char::from(byte));
        let mut value = response();
        value
            .hits
            .first_mut()
            .ok_or("test hit required")?
            .relative_path = invalid.clone();
        assert!(value.validate(Role::Consumer).is_err());
        value.hits.clear();
        value.unreadable.push(Unreadable {
            relative_path: invalid,
            error_kind: "NotFound".to_owned(),
        });
        assert!(value.validate(Role::Consumer).is_err());
    }
    Ok(())
}
