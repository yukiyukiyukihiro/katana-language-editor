#[cfg(test)]
mod config_reference;

#[cfg(test)]
mod tests {
    use katana_markdown_linter::{MarkdownFormatter, MarkdownLinter};

    pub(super) const INPUT: &str = include_str!(
        "../../../../crates/katana-language-editor/src/markdown/fixtures/frontmatter-adjacent.input.md"
    );
    pub(super) const EXPECTED: &str = include_str!(
        "../../../../crates/katana-language-editor/src/markdown/fixtures/frontmatter-adjacent.expected.md"
    );

    fn layout_options() -> katana_markdown_linter::LintOptions {
        MarkdownFormatter::layout_lint_options()
    }

    fn set_md022(
        options: &mut katana_markdown_linter::LintOptions,
        enabled: bool,
    ) -> Result<(), katana_markdown_linter::Error> {
        let config = options.rules.get_mut("MD022").ok_or_else(|| {
            katana_markdown_linter::Error::new("reference MD022 metadata is missing")
        })?;
        config.enabled = enabled;
        Ok(())
    }

    fn fix(
        input: &str,
        options: &katana_markdown_linter::LintOptions,
    ) -> Result<(String, usize), katana_markdown_linter::Error> {
        let result = MarkdownLinter::fix(input, options)?;
        Ok((result.content, result.applied_fixes))
    }

    #[test]
    fn old_default_md022_matches_shared_expected() -> Result<(), katana_markdown_linter::Error> {
        let (content, fixes) = fix(INPUT, &layout_options())?;
        assert_eq!(content, EXPECTED);
        assert_eq!(fixes, 1);
        Ok(())
    }

    #[test]
    fn old_md022_ignores_include_front_matter_false() -> Result<(), katana_markdown_linter::Error> {
        let mut options = layout_options();
        options
            .rules
            .get_mut("MD022")
            .ok_or_else(|| {
                katana_markdown_linter::Error::new("reference MD022 metadata is missing")
            })?
            .properties
            .insert("include_front_matter".to_owned(), "false".to_owned());
        let (content, fixes) = fix(INPUT, &options)?;
        assert_eq!(content, EXPECTED);
        assert_eq!(fixes, 1);
        Ok(())
    }

    #[test]
    fn missing_md022_entry_uses_enabled_default() -> Result<(), katana_markdown_linter::Error> {
        let mut options = layout_options();
        options.rules.remove("MD022");
        let (content, fixes) = fix(INPUT, &options)?;
        assert_eq!(content, EXPECTED);
        assert_eq!(fixes, 1);
        Ok(())
    }

    #[test]
    fn disabled_md022_preserves_input() -> Result<(), katana_markdown_linter::Error> {
        let mut options = layout_options();
        set_md022(&mut options, false)?;
        let (content, fixes) = fix(INPUT, &options)?;
        assert_eq!(content, INPUT);
        assert_eq!(fixes, 0);
        Ok(())
    }
}
