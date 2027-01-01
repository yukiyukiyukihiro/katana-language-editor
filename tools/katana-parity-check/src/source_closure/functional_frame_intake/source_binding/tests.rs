use super::*;
use std::collections::BTreeMap;

const FIXTURE_LINES: (usize, usize) = (12, 18);
const CONTINUATION_LINES: (usize, usize) = (81, 87);

fn anchor() -> SourceAnchor {
    SourceAnchor {
        path: "fixed/source.rs".into(),
        start_line: FIXTURE_LINES.0,
        end_line: FIXTURE_LINES.1,
        source_sha256: "sha256:file".into(),
        excerpt_sha256: "sha256:excerpt".into(),
    }
}

fn binding(source: Vec<SourceAnchor>) -> FunctionalSourceBinding {
    FunctionalSourceBinding {
        schema: "kle.functional-source-binding-diagnostic.v2".into(),
        case: "case".into(),
        katana_revision: "revision".into(),
        source,
        artifacts: BTreeMap::new(),
    }
}

fn collapse_route_diagnostic() -> FunctionalSourceBinding {
    let mut continuation = anchor();
    continuation.path = LIFECYCLE.into();
    (continuation.start_line, continuation.end_line) = CONTINUATION_LINES;
    let mut header = anchor();
    header.path = HEADER_ANCHOR.path.into();
    header.start_line = HEADER_ANCHOR.start_line;
    header.end_line = HEADER_ANCHOR.end_line;
    let mut diagnostic = binding(vec![header, continuation]);
    diagnostic.case = COLLAPSE_ACTIVE_CASE.into();
    diagnostic.katana_revision = FIXED_KATANA_REVISION.into();
    diagnostic
}

#[test]
fn collapse_route_requires_exact_header_and_separate_continuation() -> Result<(), String> {
    let plan = (
        HEADER_ANCHOR.path,
        HEADER_ANCHOR.start_line,
        HEADER_ANCHOR.end_line,
        "sha256:file",
    );
    let mut diagnostic = collapse_route_diagnostic();
    let bytes = |data: &FunctionalSourceBinding| {
        serde_json::to_vec(data).map_err(|error| error.to_string())
    };
    assert!(matches_active_collapse_binding(&bytes(&diagnostic)?, plan)?);
    assert!(!matches_active_collapse_binding(
        &bytes(&diagnostic)?,
        (LIFECYCLE, 81, 87, "sha256:file")
    )?);
    diagnostic.case = CLEAR_ACTIVE_CASE.into();
    assert!(!matches_active_collapse_binding(
        &bytes(&diagnostic)?,
        plan
    )?);
    diagnostic.case = COLLAPSE_ACTIVE_CASE.into();
    diagnostic.source.pop();
    assert!(!matches_active_collapse_binding(
        &bytes(&diagnostic)?,
        plan
    )?);
    Ok(())
}

#[test]
fn accepts_one_exact_fixed_source_anchor_match() {
    assert!(
        binding(vec![anchor()])
            .verify_expected_fixed_source_anchor(&anchor())
            .is_ok()
    );
}

#[test]
fn rejects_any_fixed_source_anchor_field_mismatch() {
    for mutate in [
        |value: &mut SourceAnchor| value.path = "other/source.rs".into(),
        |value: &mut SourceAnchor| value.start_line += 1,
        |value: &mut SourceAnchor| value.end_line += 1,
        |value: &mut SourceAnchor| value.source_sha256 = "sha256:other-file".into(),
        |value: &mut SourceAnchor| value.excerpt_sha256 = "sha256:other-excerpt".into(),
    ] {
        let mut expected = anchor();
        mutate(&mut expected);
        assert!(
            binding(vec![anchor()])
                .verify_expected_fixed_source_anchor(&expected)
                .is_err()
        );
    }
}

#[test]
fn rejects_duplicate_fixed_source_anchor_matches() {
    let expected = anchor();
    assert_eq!(
        binding(vec![anchor(), anchor()]).verify_expected_fixed_source_anchor(&expected),
        Err("expected fixed source anchor is not unique in binding".into())
    );
}

#[test]
fn binds_expansion_skip_separately_from_collapsed_active_fallback() -> Result<(), String> {
    let expansion = case_anchors(EXPANSION_SKIP_CASE)?;
    let fallback = case_anchors(COLLAPSE_ACTIVE_CASE)?;
    let clear = case_anchors(CLEAR_ACTIVE_CASE)?;
    let outside = case_anchors(PRESERVE_OUTSIDE_ACTIVE_CASE)?;
    assert_eq!((expansion[0].start_line, expansion[0].end_line), (66, 68));
    assert_eq!((fallback[0].start_line, fallback[0].end_line), (81, 87));
    assert_eq!(outside[0].path, LIFECYCLE);
    assert_eq!((outside[0].start_line, outside[0].end_line), (73, 80));
    assert_eq!(outside[0].marker, "if !group_members.contains(&path_str)");
    assert_ne!(expansion[0].marker, fallback[0].marker);
    assert_eq!(fallback[0].start_line, clear[0].start_line);
    assert_eq!(fallback[0].end_line, clear[0].end_line);
    assert_eq!(fallback[0].marker, clear[0].marker);
    Ok(())
}

#[test]
fn rejects_unknown_case_without_an_empty_binding() {
    assert!(
        matches!(case_anchors("unknown-case"), Err(error) if error == "unknown functional source binding case: unknown-case")
    );
}
