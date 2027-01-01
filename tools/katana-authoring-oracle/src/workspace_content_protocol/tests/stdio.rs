use std::io::Cursor;

use super::{TestResult, request_value, response};
use crate::workspace_content_protocol::{
    MAX_REQUEST_BYTES, MAX_RESPONSE_BYTES,
    dto::{Response, Role},
    stdio::{read_request, write_response},
};

#[test]
fn accepts_exact_request_limit_and_rejects_one_extra_byte() -> TestResult {
    let mut bytes = serde_json::to_vec(&request_value())?;
    bytes.resize(MAX_REQUEST_BYTES, b' ');
    assert!(read_request(Cursor::new(&bytes)).is_ok());
    bytes.push(b' ');
    assert!(read_request(Cursor::new(bytes)).is_err());
    Ok(())
}

#[test]
fn stops_reading_after_request_limit_plus_one() {
    let bytes = vec![b' '; MAX_REQUEST_BYTES * 2];
    let mut cursor = Cursor::new(bytes);
    assert!(read_request(&mut cursor).is_err());
    assert_eq!(cursor.position(), (MAX_REQUEST_BYTES + 1) as u64);
}

#[test]
fn writes_exact_response_limit_then_rejects_one_extra_byte_without_output() -> TestResult {
    let mut value = response();
    let hit = value.hits.first_mut().ok_or("test hit required")?;
    hit.snippet.clear();
    hit.end_byte = 0;
    let overhead = serde_json::to_vec(&value)?.len();
    value.hits.first_mut().ok_or("test hit required")?.snippet =
        "x".repeat(MAX_RESPONSE_BYTES - overhead);
    let mut bytes = Vec::new();
    write_response(&mut bytes, &value, Role::Consumer)?;
    assert_eq!(bytes.len(), MAX_RESPONSE_BYTES);
    value
        .hits
        .first_mut()
        .ok_or("test hit required")?
        .snippet
        .push('x');
    let mut rejected = Vec::new();
    assert!(write_response(&mut rejected, &value, Role::Consumer).is_err());
    assert!(rejected.is_empty());
    Ok(())
}

#[test]
fn caps_encoded_json_including_escape_expansion() -> TestResult {
    let mut value = response();
    value.hits.first_mut().ok_or("test hit required")?.snippet =
        "\0".repeat(MAX_RESPONSE_BYTES / 6);
    let mut bytes = Vec::new();
    assert!(write_response(&mut bytes, &value, Role::Consumer).is_err());
    assert!(bytes.is_empty());
    Ok(())
}

#[test]
fn rejects_invalid_response_before_writing_any_bytes() {
    let mut value = response();
    value.schema = "incorrect".to_owned();
    let mut bytes = Vec::new();
    assert!(write_response(&mut bytes, &value, Role::Consumer).is_err());
    assert!(bytes.is_empty());
}

#[test]
fn emits_a_single_json_object_without_trailing_output() -> TestResult {
    let mut bytes = Vec::new();
    write_response(&mut bytes, &response(), Role::Consumer)?;
    let decoded: Response = serde_json::from_slice(&bytes)?;
    decoded.validate(Role::Consumer)?;
    assert_eq!(bytes.first(), Some(&b'{'));
    assert_eq!(bytes.last(), Some(&b'}'));
    Ok(())
}
