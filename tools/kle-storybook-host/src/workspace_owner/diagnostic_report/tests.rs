use super::{DiagnosticSeverity, LintOptions, WorkspaceDiagnosticSource, evaluate, md013};
use katana_markdown_linter::RuleConfig;
use serde_json::json;
use std::path::{Path, PathBuf};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn diagnostics_use_configured_severity_without_reenabling_disabled_rules() -> TestResult {
    for (enabled, severity, expected) in [
        (true, "error", Some(DiagnosticSeverity::Error)),
        (true, "warning", Some(DiagnosticSeverity::Warning)),
        (true, "ignore", None),
        (false, "error", None),
    ] {
        let mut options = LintOptions::default();
        options.rules.entry("MD001".into()).or_default().enabled = enabled;
        let source = WorkspaceDiagnosticSource {
            path: PathBuf::from("sample.md"),
            text: "# Title\n### Skipped\n".into(),
        };
        let settings = json!({"linter": {"rule_severity": {"MD001": severity}}});
        let result = evaluate(&source, &options, &settings)?;
        assert_eq!(
            result
                .iter()
                .find(|d| d.rule_id == "MD001")
                .map(|d| d.severity),
            expected,
        );
    }
    Ok(())
}

#[test]
fn md013_checks_each_markdown_line_kind() -> TestResult {
    for (text, property, limit, scope) in [
        ("あいう\n", "line_length", "1", None),
        ("# あいう\n", "heading_line_length", "3", Some("headings")),
        (
            "```\nあいう\n```\n",
            "code_block_line_length",
            "1",
            Some("code_blocks"),
        ),
        (
            "| abc |\n| --- |\n| あ |\n",
            "line_length",
            "3",
            Some("tables"),
        ),
    ] {
        assert_line_kind(text, property, limit, scope)?;
    }
    Ok(())
}

fn assert_line_kind(text: &str, property: &str, limit: &str, scope: Option<&str>) -> TestResult {
    let mut options = options_for_limit(property, limit);
    let path = Path::new("multibyte.md");
    assert!(md013::has_unsafe_boundary(&options, path, text), "{text}");
    if let Some(scope) = scope {
        options
            .rules
            .get_mut(md013::RULE_ID)
            .ok_or("MD013 rule")?
            .properties
            .insert(scope.into(), "false".into());
        assert!(!md013::has_unsafe_boundary(&options, path, text), "{text}");
    }
    Ok(())
}

#[test]
fn invalid_property_does_not_disable_md013_for_the_document() {
    let options = options_for_limit("line_length", "invalid");
    let path = Path::new("fallback.md");
    assert!(!md013::has_unsafe_boundary(&options, path, &"a".repeat(81)));
    let crossing = format!("{}あ", "a".repeat(79));
    assert!(md013::has_unsafe_boundary(&options, path, &crossing));
}

#[test]
fn md013_does_not_suppress_a_limit_at_a_valid_boundary() {
    let boundary = options_for_limit("line_length", "3");
    assert!(!md013::has_unsafe_boundary(
        &boundary,
        Path::new("boundary.md"),
        "あいう\n"
    ));
}

fn options_for_limit(property: &str, limit: &str) -> LintOptions {
    let mut options = LintOptions::default();
    let mut rule = RuleConfig {
        enabled: true,
        ..RuleConfig::default()
    };
    rule.properties.insert(property.into(), limit.into());
    options.rules.insert(md013::RULE_ID.into(), rule);
    options
}
