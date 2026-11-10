pub(super) fn wrap(
    text: &str,
    lo: usize,
    hi: usize,
    prefix: &str,
    suffix: &str,
    empty: &str,
) -> (String, usize, usize) {
    let selected = &text[lo..hi];
    let inner = if selected.is_empty() { empty } else { selected };
    let start = lo + prefix.len();
    let end = start + inner.len();
    (
        format!("{}{}{}{}", &text[..lo], prefix, inner, suffix) + &text[hi..],
        start,
        end,
    )
}

pub(super) fn insert(text: &str, at: usize, snippet: &str) -> (String, usize, usize) {
    let cursor = at + snippet.len();
    (
        format!("{}{}{}", &text[..at], snippet, &text[at..]),
        cursor,
        cursor,
    )
}
