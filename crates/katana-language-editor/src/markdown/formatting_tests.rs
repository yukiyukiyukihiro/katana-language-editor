use super::{MarkdownFormattingError, MarkdownLintOptions, MarkdownLintRuleConfig};
use crate::editing::{ByteSelection, DocumentSnapshot, EditingError};
use crate::markdown::MarkdownEditor;
use std::collections::HashMap;

const TEST_REVISION: u64 = 4;

fn options_with(rules: &[(&str, bool)]) -> MarkdownLintOptions {
    let mut all = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options();
    for config in all.rules.values_mut() {
        config.enabled = false;
    }
    for (id, enabled) in rules {
        all.rules.insert(
            (*id).to_owned(),
            MarkdownLintRuleConfig {
                enabled: *enabled,
                properties: HashMap::new(),
            },
        );
    }
    all
}

fn snapshot(text: &str, read_only: bool) -> Result<DocumentSnapshot, EditingError> {
    DocumentSnapshot::new(text, ByteSelection::new(0, 0), TEST_REVISION, read_only)
}

#[test]
fn applies_formatting_fixes_and_honors_disabled_rules() -> Result<(), Box<dyn std::error::Error>> {
    let source = "# Heading\nparagraph\n";
    let options = options_with(&[("MD022", true)]);
    let input = snapshot(source, false)?;
    let input_before = input.clone();
    let options_before = options.clone();
    let outcome = MarkdownEditor::format(&input, true, &options)?;
    assert_eq!(outcome.content(), "# Heading\n\nparagraph\n");
    assert_eq!(outcome.fix_count(), 1);
    assert_eq!(input, input_before);
    assert_eq!(options, options_before);

    let disabled = options_with(&[("MD022", false)]);
    let outcome = MarkdownEditor::format(&snapshot(source, false)?, true, &disabled)?;
    assert_eq!(outcome.content(), source);
    assert_eq!(outcome.fix_count(), 0);
    Ok(())
}

#[test]
fn unrelated_rule_does_not_trim_trailing_space() -> Result<(), Box<dyn std::error::Error>> {
    let options = options_with(&[("MD009", true)]);
    let outcome = MarkdownEditor::format(&snapshot("tail \n", false)?, true, &options)?;
    assert_eq!(outcome.content(), "tail \n");
    assert_eq!(outcome.fix_count(), 0);
    Ok(())
}

#[test]
fn final_newline_preserves_japanese_and_exact_variation_selector()
-> Result<(), Box<dyn std::error::Error>> {
    let options = options_with(&[("MD047", true)]);
    let outcome = MarkdownEditor::format(&snapshot("日本語⭐️", false)?, true, &options)?;
    assert_eq!(outcome.content(), "日本語⭐️\n");
    assert_eq!(outcome.fix_count(), 1);
    Ok(())
}

#[test]
fn preserves_exact_input_when_disabled_or_no_formatting_rule_is_enabled()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "⭐️\r\nsecond\r\n";
    let options = options_with(&[("MD022", false)]);
    for enabled in [false, true] {
        let outcome = MarkdownEditor::format(&snapshot(source, false)?, enabled, &options)?;
        assert_eq!(outcome.content(), source);
        assert_eq!(outcome.fix_count(), 0);
    }
    Ok(())
}

#[test]
fn accepts_empty_content_and_preserves_snapshot_and_options()
-> Result<(), Box<dyn std::error::Error>> {
    let input = snapshot("", false)?;
    let options = options_with(&[("MD022", true)]);
    let input_before = input.clone();
    let options_before = options.clone();
    let outcome = MarkdownEditor::format(&input, true, &options)?;
    assert_eq!(outcome.content(), "");
    assert_eq!(outcome.fix_count(), 0);
    assert_eq!(input, input_before);
    assert_eq!(options, options_before);
    Ok(())
}

#[test]
fn rejects_read_only_even_when_disabled() -> Result<(), Box<dyn std::error::Error>> {
    for enabled in [false, true] {
        let result = MarkdownEditor::format(
            &snapshot("text", true)?,
            enabled,
            &MarkdownLintOptions::default(),
        );
        assert!(matches!(
            result,
            Err(MarkdownFormattingError::Editing(EditingError::ReadOnly))
        ));
    }
    Ok(())
}
