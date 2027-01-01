use std::io::Cursor;

use serde_json::json;

use super::{TestResult, request_value, root};
use crate::workspace_content_protocol::{paths::relative_wire, stdio::read_request};

#[test]
fn rejects_unsafe_candidate_spellings_before_normalization() -> TestResult {
    for candidate in unsafe_candidates() {
        let mut value = request_value();
        value["candidate_files"] = json!([candidate]);
        assert!(read_request(Cursor::new(serde_json::to_vec(&value)?)).is_err());
    }
    Ok(())
}

fn unsafe_candidates() -> [&'static str; 20] {
    [
        "",
        ".",
        "..",
        "a/./b.md",
        "a/../b.md",
        "/a.md",
        "//server/a.md",
        "C:/a.md",
        "C:a.md",
        "\\\\server\\share\\a.md",
        "\\a.md",
        "a\\b.md",
        "a:b.md",
        "a//b.md",
        "a/",
        "a/.",
        "a/..",
        "a\0b.md",
        "a\nb.md",
        "a\tb.md",
    ]
}

#[test]
fn accepts_unicode_forward_slash_names_and_preserves_order_duplicates() -> TestResult {
    let names = [
        "z.MD",
        "日本語/⭐\u{fe0f}.markdown",
        "a b/..name.md",
        "z.MD",
    ];
    let mut value = request_value();
    value["candidate_files"] = json!(names);
    let request = read_request(Cursor::new(serde_json::to_vec(&value)?))?;
    assert_eq!(request.candidate_files, names);
    for candidate in names {
        assert_eq!(relative_wire(root(), &root().join(candidate))?, candidate);
    }
    Ok(())
}

#[test]
fn rejects_relative_or_control_root() -> TestResult {
    for invalid in [
        "",
        ".",
        "relative/root",
        "../root",
        "/root\0invalid",
        "/root\ninvalid",
        "/root\tinvalid",
    ] {
        let mut value = request_value();
        value["root"] = json!(invalid);
        assert!(read_request(Cursor::new(serde_json::to_vec(&value)?)).is_err());
    }
    Ok(())
}

#[test]
fn rejects_all_ascii_controls_in_candidate_and_runner_root() -> TestResult {
    for byte in (0_u8..32).chain(std::iter::once(127)) {
        let control = char::from(byte);
        let mut candidate = request_value();
        candidate["candidate_files"] = json!([format!("nested/{control}one.md")]);
        assert!(read_request(Cursor::new(serde_json::to_vec(&candidate)?)).is_err());
        let mut controlled_root = request_value();
        controlled_root["root"] = json!(format!("{}{control}suffix", root().display()));
        assert!(read_request(Cursor::new(serde_json::to_vec(&controlled_root)?)).is_err());
    }
    Ok(())
}

#[test]
fn rejects_outside_and_non_file_relative_results() {
    let outside = root().with_file_name("kle-oracle-other").join("one.md");
    assert!(relative_wire(root(), &outside).is_err());
    assert!(relative_wire(root(), root()).is_err());
    assert!(relative_wire(root(), &root().join("../one.md")).is_err());
}
