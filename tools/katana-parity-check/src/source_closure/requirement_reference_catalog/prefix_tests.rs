use super::super::{
    declarations,
    model::{Candidate, ImplContext, SyntaxEvidence},
    source_text::SourceText,
};
use crate::source_closure::fingerprint::sha256_hex;

const SOURCE: &str = r##"#![doc = "日本語⭐️"]
const LABEL: &str = "日本語⭐️";
/* 日本語⭐️ */ mod nested {
    trait Ops<T> { fn run(&self); }
    impl<T> Ops<T> for Remote<T> where T: Copy {
        fn run(&self) { fn inside() {} }
    }
    impl<T> !a::Marker<T> for Remote<T> where T: Copy {
        fn negative(&self) {}
    }
}
"##;

#[test]
fn bom_and_parsed_shebang_offsets_preserve_all_original_evidence() -> Result<(), String> {
    for prefix in [
        "",
        "\u{feff}",
        "#!/usr/bin/env rust-script\n",
        "#!/usr/bin/env rust-script\r\n",
        "\u{feff}#!/usr/bin/env rust-script\n",
        "\u{feff}#!/usr/bin/env rust-script\r\n",
        "\u{feff}#!/usr/bin/env rust-script 日本語⭐️\r\n",
    ] {
        check_prefix(prefix, SOURCE)?;
        check_prefix(prefix, &SOURCE.replace('\n', "\r\n"))?;
    }
    Ok(())
}

#[test]
fn inner_attributes_with_shebang_like_spacing_are_not_stripped() -> Result<(), String> {
    let source = SOURCE.replacen("#![", "#! /* 日本語⭐️ */ [", 1);
    for prefix in ["", "\u{feff}", "#!/usr/bin/env rust-script\n"] {
        check_prefix(prefix, &source)?;
    }
    Ok(())
}

#[test]
fn prefix_only_rust_files_remain_valid_without_declarations() -> Result<(), String> {
    for source in [
        "\u{feff}",
        "#!/usr/bin/env rust-script",
        "\u{feff}#!/usr/bin/env rust-script\r\n",
    ] {
        assert!(
            declarations::collect("file.rs", source, &sha256_hex(source.as_bytes()))?.is_empty()
        );
    }
    Ok(())
}

#[test]
fn original_evidence_rejects_out_of_bounds_and_non_utf8_boundaries() -> Result<(), String> {
    let syntax = syn::parse_file("").map_err(|error| error.to_string())?;
    let ident = syn::parse_str::<syn::Ident>("abc").map_err(|error| error.to_string())?;
    for original in ["x", "éé"] {
        let source = SourceText::new(original, &syntax)?;
        assert!(source.evidence(ident.span()).is_err());
    }
    let syntax = syn::parse_file("#!x").map_err(|error| error.to_string())?;
    assert!(SourceText::new("x", &syntax).is_err());
    assert!(SourceText::new("éé", &syntax).is_err());
    Ok(())
}

fn check_prefix(prefix: &str, body: &str) -> Result<(), String> {
    let baseline = declarations::collect("file.rs", body, &sha256_hex(body.as_bytes()))?;
    let original = format!("{prefix}{body}");
    let hash = sha256_hex(original.as_bytes());
    let adjusted = declarations::collect("file.rs", &original, &hash)?;
    assert_eq!(baseline.len(), 4);
    for (candidate, raw) in baseline.iter().zip([
        "fn run(&self);",
        "fn run(&self) { fn inside() {} }",
        "fn inside() {}",
        "fn negative(&self) {}",
    ]) {
        let start = body.find(raw).ok_or("missing original declaration")?;
        assert_eq!(candidate.raw, raw);
        assert_eq!(candidate.span.start, start);
        assert_eq!(candidate.span.end, start + raw.len());
    }
    assert_eq!(baseline.len(), adjusted.len());
    for (expected, actual) in baseline.iter().zip(&adjusted) {
        assert_eq!(actual.file_sha256, hash);
        check_candidate(&original, expected, actual, prefix.len());
    }
    Ok(())
}

fn check_candidate(original: &str, expected: &Candidate, actual: &Candidate, shift: usize) {
    assert_eq!(actual.path, expected.path);
    assert_eq!(actual.name, expected.name);
    assert_eq!(actual.kind, expected.kind);
    assert_eq!(actual.owner_paths, expected.owner_paths);
    assert_eq!(actual.unresolved, expected.unresolved);
    assert_eq!(actual.span.start, expected.span.start + shift);
    assert_eq!(actual.span.end, expected.span.end + shift);
    assert_eq!(actual.raw, expected.raw);
    assert_eq!(actual.node_sha256, sha256_hex(actual.raw.as_bytes()));
    assert_eq!(actual.node_sha256, expected.node_sha256);
    assert_eq!(
        original.get(actual.span.start..actual.span.end),
        Some(actual.raw.as_str())
    );
    assert_eq!(actual.ancestors.len(), expected.ancestors.len());
    check_ancestor_candidates(original, expected, actual, shift);
    check_context(
        original,
        expected.impl_context.as_ref(),
        actual.impl_context.as_ref(),
        shift,
    );
}

fn check_context(
    original: &str,
    expected: Option<&ImplContext>,
    actual: Option<&ImplContext>,
    shift: usize,
) {
    match (expected, actual) {
        (None, None) => {}
        (Some(expected), Some(actual)) => {
            assert_eq!(actual.negative, expected.negative);
            for (expected, actual) in [
                (Some(&expected.evidence), Some(&actual.evidence)),
                (Some(&expected.self_type), Some(&actual.self_type)),
                (expected.trait_path.as_ref(), actual.trait_path.as_ref()),
                (expected.generics.as_ref(), actual.generics.as_ref()),
                (expected.where_clause.as_ref(), actual.where_clause.as_ref()),
            ] {
                check_optional_evidence(original, expected, actual, shift);
            }
        }
        _ => assert_eq!(
            expected.is_some(),
            actual.is_some(),
            "impl context presence changed"
        ),
    }
}

fn check_optional_evidence(
    original: &str,
    expected: Option<&SyntaxEvidence>,
    actual: Option<&SyntaxEvidence>,
    shift: usize,
) {
    match (expected, actual) {
        (None, None) => {}
        (Some(expected), Some(actual)) => check_evidence(original, expected, actual, shift),
        _ => assert_eq!(
            expected.is_some(),
            actual.is_some(),
            "syntax evidence presence changed"
        ),
    }
}

fn check_evidence(
    original: &str,
    expected: &SyntaxEvidence,
    actual: &SyntaxEvidence,
    shift: usize,
) {
    assert_eq!(actual.span.start, expected.span.start + shift);
    assert_eq!(actual.span.end, expected.span.end + shift);
    assert_eq!(actual.raw, expected.raw);
    assert_eq!(actual.sha256, expected.sha256);
    assert_eq!(actual.sha256, sha256_hex(actual.raw.as_bytes()));
    assert_eq!(
        original.get(actual.span.start..actual.span.end),
        Some(actual.raw.as_str())
    );
}

fn check_ancestor_candidates(
    original: &str,
    expected: &Candidate,
    actual: &Candidate,
    shift: usize,
) {
    for (expected, actual) in expected.ancestors.iter().zip(&actual.ancestors) {
        assert_eq!(actual.kind, expected.kind);
        assert_eq!(actual.name, expected.name);
        check_evidence(original, &expected.evidence, &actual.evidence, shift);
        check_context(
            original,
            expected.impl_context.as_ref(),
            actual.impl_context.as_ref(),
            shift,
        );
    }
}
