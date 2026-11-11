use super::*;
use crate::source_closure::requirement_reference_occurrences::line_range_selector;

#[test]
fn rejects_noncanonical_or_unbounded_line_range_spelling() {
    assert_eq!(
        line_range_selector("src/file.rs:1-3"),
        Some(("src/file.rs", 1, 3))
    );
    for invalid in [
        "file.rs:0-4",
        "file.rs:04-5",
        "file.rs:3-1",
        "file.rs:1",
        "file.rs:1-+2",
        "file.rs:1-2-3",
        "file.rs::1-2",
        "src/{a,b}.rs:1-2",
        "file.rs:1-999999999999999999999999999999999999",
    ] {
        assert!(line_range_selector(invalid).is_none(), "{invalid}");
    }
}

#[test]
fn captures_byte_offsets_and_raw_line_endings_without_truncation() -> Result<(), String> {
    let source = "let 日本 = 1;\r\n\r\nvalue();";
    let file = FileIdentity {
        path: "src/file.rs".into(),
        sha256: sha256_hex(source.as_bytes()),
    };
    let range = capture(&file, source, 2, 3).ok_or("expected lines 2 and 3")?;
    assert_eq!(range.excerpt.raw, "\r\nvalue();");
    assert_eq!(range.excerpt.span.start, "let 日本 = 1;\r\n".len());
    assert_eq!(range.excerpt.span.end, source.len());
    assert_eq!(
        range.excerpt.sha256,
        sha256_hex(range.excerpt.raw.as_bytes())
    );
    assert_eq!(range.file, file);
    assert!(capture(&file, source, 1, 4).is_none());
    assert!(capture(&file, source, 4, 4).is_none());
    assert!(capture(&file, source, 0, 1).is_none());
    assert!(capture(&file, "", 1, 1).is_none());
    Ok(())
}
