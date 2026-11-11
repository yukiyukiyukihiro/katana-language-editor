use katana_markdown_linter::{Error, MarkdownFormatter, MarkdownLintConfig, MarkdownLinter};
use std::path::Path;

fn bundled_config() -> Result<MarkdownLintConfig, Error> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../kle-storybook-host/assets/katana-markdownlint.json");
    if !path.is_file() {
        return Err(Error::new("fixed KatanA config asset is missing"));
    }
    MarkdownLintConfig::load(&path)
}

#[test]
fn old_config_api_resolves_fixed_katana_rule_policy() -> Result<(), Error> {
    let config = bundled_config()?;
    assert!(config.validate_cached_rules().is_empty());
    let options = config.to_lint_options();
    for id in ["MD013", "MD024", "MD041"] {
        let rule = options.rules.get(id).ok_or_else(|| Error::new(id))?;
        assert!(!rule.enabled, "{id}");
    }
    assert!(options.rules["MD022"].enabled);
    Ok(())
}

#[test]
fn old_config_api_keeps_fixed_katana_properties() -> Result<(), Error> {
    let options = bundled_config()?.to_lint_options();
    for (id, property, expected) in [
        ("MD007", "start_indent", "2"),
        ("MD007", "start_indented", "false"),
        ("MD012", "maximum", "1"),
        ("MD048", "style", "consistent"),
        ("MD049", "style", "asterisk"),
        ("MD050", "style", "asterisk"),
    ] {
        assert_eq!(options.rules[id].properties[property], expected);
    }
    Ok(())
}

#[test]
fn old_default_format_matches_shared_front_matter_fixture() -> Result<(), Error> {
    let mut options = bundled_config()?.to_lint_options();
    let metadata = MarkdownFormatter::layout_lint_options();
    for (id, config) in &mut options.rules {
        if !metadata.rules.get(id).is_some_and(|rule| rule.enabled) {
            config.enabled = false;
        }
    }
    let result = MarkdownLinter::fix(super::tests::INPUT, &options)?;
    assert_eq!(result.content, super::tests::EXPECTED);
    assert_eq!(result.applied_fixes, 1);
    Ok(())
}
