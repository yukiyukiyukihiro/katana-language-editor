use super::FormattingPolicy;
use crate::editing::{ByteSelection, DocumentSnapshot, EditingError};
use crate::markdown::MarkdownEditor;

const INPUT: &str = include_str!("fixtures/frontmatter-adjacent.input.md");
const EXPECTED: &str = include_str!("fixtures/frontmatter-adjacent.expected.md");

fn snapshot(text: &str, read_only: bool) -> Result<DocumentSnapshot, EditingError> {
    DocumentSnapshot::new(text, ByteSelection::new(0, 0), 1, read_only)
}

#[test]
fn md022_legacy_config_formats_fixture_front_matter_heading()
-> Result<(), Box<dyn std::error::Error>> {
    let mut options = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options();
    let md022 = options
        .rules
        .get_mut("MD022")
        .ok_or("metadata MD022 missing")?;
    md022.enabled = true;
    let before = options.clone();
    let outcome = MarkdownEditor::format(&snapshot(INPUT, false)?, true, &options)?;
    assert_eq!(outcome.content(), EXPECTED);
    assert_eq!(outcome.fix_count(), 1);
    assert_eq!(options, before);
    Ok(())
}

#[test]
fn md022_explicitly_disabled_is_not_enabled_by_front_matter_compatibility()
-> Result<(), Box<dyn std::error::Error>> {
    let mut options = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options();
    let md022 = options
        .rules
        .get_mut("MD022")
        .ok_or("metadata MD022 missing")?;
    md022.enabled = false;
    let outcome = MarkdownEditor::format(&snapshot(INPUT, false)?, true, &options)?;
    assert_eq!(outcome.content(), INPUT);
    assert_eq!(outcome.fix_count(), 0);
    Ok(())
}

#[test]
fn missing_md022_compatibility_formats_the_same_fixture() -> Result<(), Box<dyn std::error::Error>>
{
    let mut options = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options();
    options.rules.remove("MD022");
    let outcome = MarkdownEditor::format(&snapshot(INPUT, false)?, true, &options)?;
    assert_eq!(outcome.content(), EXPECTED);
    assert_eq!(outcome.fix_count(), 1);
    Ok(())
}

#[test]
fn compatibility_policy_enables_front_matter_without_mutating_options()
-> Result<(), Box<dyn std::error::Error>> {
    let mut options = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options();
    let md022 = options
        .rules
        .get_mut("MD022")
        .ok_or("metadata MD022 missing")?;
    md022.enabled = true;
    md022
        .properties
        .insert("include_front_matter".to_owned(), "false".to_owned());
    let original = options.clone();
    let prepared = FormattingPolicy::prepare(&options);
    assert_eq!(
        prepared.rules["MD022"].properties["include_front_matter"],
        "true"
    );
    assert_eq!(options, original);
    let outcome = MarkdownEditor::format(&snapshot(INPUT, false)?, true, &options)?;
    assert_eq!(outcome.content(), EXPECTED);
    assert_eq!(outcome.fix_count(), 1);
    Ok(())
}
