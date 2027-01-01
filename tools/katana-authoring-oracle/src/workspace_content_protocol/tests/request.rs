use std::io::Cursor;

use serde_json::json;

use super::{TestResult, duplicate_key, request_value};
use crate::workspace_content_protocol::stdio::read_request;

#[test]
fn rejects_wrong_schema() -> TestResult {
    let mut value = request_value();
    value["schema"] = json!("kle.workspace-content-comparison.v2");
    assert!(read_request(Cursor::new(serde_json::to_vec(&value)?)).is_err());
    Ok(())
}

#[test]
fn rejects_wrong_field_types() -> TestResult {
    let cases = [
        ("schema", json!(1)),
        ("root", json!([])),
        ("candidate_files", json!("one.md")),
        ("candidate_files", json!([1])),
        ("query", json!(false)),
        ("case_sensitive", json!(0)),
        ("whole_word", json!("false")),
        ("regex", json!(null)),
        ("limit", json!(true)),
        ("limit", json!("10")),
        ("limit", json!(1.0)),
        ("limit", json!(-1)),
    ];
    for (field, invalid) in cases {
        let mut value = request_value();
        value[field] = invalid;
        assert!(read_request(Cursor::new(serde_json::to_vec(&value)?)).is_err());
    }
    Ok(())
}

#[test]
fn rejects_unknown_fields() -> TestResult {
    let mut value = request_value();
    value["extra"] = json!(true);
    assert!(read_request(Cursor::new(serde_json::to_vec(&value)?)).is_err());
    Ok(())
}

#[test]
fn rejects_each_duplicate_key_without_value_intermediate() -> TestResult {
    let value = request_value();
    for key in [
        "schema",
        "root",
        "candidate_files",
        "query",
        "case_sensitive",
        "whole_word",
        "regex",
        "limit",
    ] {
        assert!(read_request(Cursor::new(duplicate_key(&value, key)?)).is_err());
    }
    Ok(())
}

#[test]
fn rejects_each_missing_field() -> TestResult {
    let value = request_value();
    let fields = value.as_object().ok_or("test object required")?;
    for missing in fields.keys() {
        let reduced: serde_json::Map<String, serde_json::Value> = fields
            .iter()
            .filter(|(key, _value)| *key != missing)
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        assert!(read_request(Cursor::new(serde_json::to_vec(&reduced)?)).is_err());
    }
    Ok(())
}

#[test]
fn rejects_limit_overflow_and_accepts_usize_max() -> TestResult {
    let mut value = request_value();
    value["limit"] = json!(usize::MAX);
    let text = serde_json::to_string(&value)?;
    assert_eq!(read_request(Cursor::new(&text))?.limit, usize::MAX);
    let overflowing = text.replace(&usize::MAX.to_string(), &format!("{}0", usize::MAX));
    assert!(read_request(Cursor::new(overflowing)).is_err());
    Ok(())
}

#[test]
fn rejects_trailing_json_or_noise_but_accepts_whitespace() -> TestResult {
    let text = serde_json::to_string(&request_value())?;
    for suffix in ["{}", "[]", "true", "noise", "\0"] {
        assert!(read_request(Cursor::new(format!("{text}{suffix}"))).is_err());
    }
    assert!(read_request(Cursor::new(format!(" \r\n\t{text}\t \r\n"))).is_ok());
    Ok(())
}

#[test]
fn rejects_empty_malformed_non_utf8_and_non_object_input() {
    for bytes in [
        b"".as_slice(),
        b"{",
        b"{\"schema\":\"\xff\"}",
        b"null",
        b"true",
        b"[]",
        b"\xef\xbb\xbf{}",
    ] {
        assert!(read_request(Cursor::new(bytes)).is_err());
    }
}

#[test]
fn rejects_struct_sequence_even_with_valid_field_order() -> TestResult {
    let value = request_value();
    let sequence = json!([
        value["schema"],
        value["root"],
        value["candidate_files"],
        value["query"],
        value["case_sensitive"],
        value["whole_word"],
        value["regex"],
        value["limit"],
    ]);
    assert!(read_request(Cursor::new(serde_json::to_vec(&sequence)?)).is_err());
    Ok(())
}
