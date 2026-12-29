use katana_markdown_linter::{LintOptions, RuleConfig, rules::markdown::DocumentContext};
use std::path::Path;

pub(super) const RULE_ID: &str = "MD013";
const DEFAULT_LINE_LIMIT: usize = 80;

pub(super) fn has_unsafe_boundary(options: &LintOptions, path: &Path, text: &str) -> bool {
    let Some(rule) = options.rules.get(RULE_ID).filter(|rule| rule.enabled) else {
        return false;
    };
    let context = DocumentContext::new(path, text);
    let limits = LineLimits {
        normal: property(rule, "line_length", DEFAULT_LINE_LIMIT),
        code: property(rule, "code_blocks", true)
            .then(|| property(rule, "code_block_line_length", DEFAULT_LINE_LIMIT)),
        heading: property(rule, "headings", true)
            .then(|| property(rule, "heading_line_length", DEFAULT_LINE_LIMIT)),
        tables: property(rule, "tables", true),
    };
    /* WHY: 固定版KatanAは対象行の途中でUTF-8が切れる場合、文書全体のMD013を抑止する。 */
    context.lines().iter().enumerate().any(|(index, line)| {
        limits
            .for_line(&context, index)
            .is_some_and(|limit| line.text.len() > limit && !line.text.is_char_boundary(limit))
    })
}

struct LineLimits {
    normal: usize,
    code: Option<usize>,
    heading: Option<usize>,
    tables: bool,
}

impl LineLimits {
    fn for_line(&self, context: &DocumentContext<'_>, index: usize) -> Option<usize> {
        if context.is_code_line(index) {
            return self.code;
        }
        if context
            .headings()
            .iter()
            .any(|heading| heading.line == index)
        {
            return self.heading;
        }
        let is_table = context
            .tables()
            .iter()
            .any(|table| (table.start_line..=table.end_line).contains(&index));
        (self.tables || !is_table).then_some(self.normal)
    }
}

fn property<T>(rule: &RuleConfig, name: &str, default: T) -> T
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    let Some(raw) = rule.properties.get(name) else {
        return default;
    };
    /* WHY: KatanA の linter_options_bridge は設定値ごとに既定値を適用する。 */
    match raw.parse() {
        Ok(value) => value,
        Err(error) => {
            tracing::warn!(name, %error, "invalid MD013 property; using configured default");
            default
        }
    }
}
