use regex::{Regex, RegexBuilder};

pub(super) fn compile_raw_regex(
    query: &str,
    case_sensitive: bool,
    whole_word: bool,
    regex: bool,
) -> Result<Option<Regex>, regex::Error> {
    if query.is_empty() {
        return Ok(None);
    }
    let pattern = if regex {
        query.to_owned()
    } else {
        regex::escape(query)
    };
    /* WHY: 固定参照のalternationへ境界を適用するため、group化しない。 */
    let pattern = if whole_word {
        format!(r"\b{pattern}\b")
    } else {
        pattern
    };
    RegexBuilder::new(&pattern)
        .case_insensitive(!case_sensitive)
        .build()
        .map(Some)
}
