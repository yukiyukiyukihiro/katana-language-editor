use crate::editing::{DocumentSnapshot, EditingError};
use katana_markdown_linter::MarkdownLinter;

pub use katana_markdown_linter::{
    LintOptions as MarkdownLintOptions, RuleConfig as MarkdownLintRuleConfig,
};

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownFormattingOutcome {
    content: String,
    fix_count: usize,
}

impl MarkdownFormattingOutcome {
    pub fn content(&self) -> &str {
        &self.content
    }

    pub const fn fix_count(&self) -> usize {
        self.fix_count
    }
}

#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum MarkdownFormattingError {
    #[error(transparent)]
    Editing(#[from] EditingError),
    #[error(transparent)]
    Linter(#[from] katana_markdown_linter::Error),
}

struct FormattingPolicy;

impl FormattingPolicy {
    fn prepare(options: &MarkdownLintOptions) -> MarkdownLintOptions {
        let formatting_rules = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options();
        let mut effective = options.clone();
        for (id, config) in &mut effective.rules {
            if !formatting_rules
                .rules
                .get(id)
                .is_some_and(|rule| rule.enabled)
            {
                config.enabled = false;
            }
        }
        Self::include_front_matter(&mut effective);
        effective
    }

    fn include_front_matter(options: &mut MarkdownLintOptions) {
        /* WHY: KML 0.19.4のMD022はfront matterも評価し、欠落entryは有効だった。 */
        let config =
            options
                .rules
                .entry("MD022".to_owned())
                .or_insert_with(|| MarkdownLintRuleConfig {
                    enabled: true,
                    ..MarkdownLintRuleConfig::default()
                });
        config
            .properties
            .insert("include_front_matter".to_owned(), "true".to_owned());
    }
}

impl super::MarkdownEditor {
    /// 固定KatanAのlayout方針で全文を整形します。文書・設定は変更せず、保存・履歴操作もしません。
    pub fn format(
        snapshot: &DocumentSnapshot,
        enabled: bool,
        effective_options: &MarkdownLintOptions,
    ) -> Result<MarkdownFormattingOutcome, MarkdownFormattingError> {
        if snapshot.is_read_only() {
            return Err(EditingError::ReadOnly.into());
        }
        if !enabled {
            return Ok(MarkdownFormattingOutcome {
                content: snapshot.text().to_owned(),
                fix_count: 0,
            });
        }
        let options = FormattingPolicy::prepare(effective_options);
        let result = MarkdownLinter::fix(snapshot.text(), &options)?;
        Ok(MarkdownFormattingOutcome {
            content: result.content,
            fix_count: result.applied_fixes,
        })
    }
}

#[cfg(test)]
#[path = "formatting_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "formatting_tests_policy.rs"]
mod policy_tests;

#[cfg(test)]
#[path = "formatting_tests_frontmatter.rs"]
mod frontmatter_tests;
