use super::MarkdownCodeKind;

pub(super) fn prefix_line(text: &str, at: usize, prefix: &str) -> (String, usize, usize) {
    let line_start = text[..at].rfind('\n').map_or(0, |index| index + 1);
    let cursor = at + prefix.len();
    (
        format!("{}{}{}", &text[..line_start], prefix, &text[line_start..]),
        cursor,
        cursor,
    )
}

pub(super) fn prefix_lines(
    text: &str,
    lo: usize,
    hi: usize,
    prefix: &str,
    numbered: bool,
) -> (String, usize, usize) {
    let line_start = text[..lo].rfind('\n').map_or(0, |index| index + 1);
    let region_end = region_end(text, lo, hi);
    let region = &text[line_start..region_end];
    let before = &text[..line_start];
    let transformed = transform_region(region, prefix, numbered);
    assemble_lines(text, line_start, region_end, before, prefix, transformed)
}

fn region_end(text: &str, lo: usize, hi: usize) -> usize {
    if lo == hi {
        text[lo..].find('\n').map_or(text.len(), |index| lo + index)
    } else {
        hi
    }
}

fn transform_region(region: &str, prefix: &str, numbered: bool) -> String {
    region
        .lines()
        .enumerate()
        .map(|(index, line)| line_prefix(line, index, prefix, numbered))
        .collect::<Vec<_>>()
        .join("\n")
}

fn line_prefix(line: &str, index: usize, prefix: &str, numbered: bool) -> String {
    if numbered {
        format!("{}. {line}", index + 1)
    } else {
        format!("{prefix}{line}")
    }
}

fn assemble_lines(
    text: &str,
    line_start: usize,
    region_end: usize,
    before: &str,
    prefix: &str,
    transformed: String,
) -> (String, usize, usize) {
    if transformed.is_empty() {
        return empty_lines(text, line_start, before, prefix);
    }
    let start = before.len() + prefix.len();
    let end = before.len() + transformed.len();
    (
        format!("{before}{transformed}{}", &text[region_end..]),
        start,
        end,
    )
}

fn empty_lines(
    text: &str,
    line_start: usize,
    before: &str,
    prefix: &str,
) -> (String, usize, usize) {
    let cursor = before.len() + prefix.len();
    (
        format!("{before}{prefix}{}", &text[line_start..]),
        cursor,
        cursor,
    )
}

pub(super) fn code(
    text: &str,
    lo: usize,
    hi: usize,
    kind: MarkdownCodeKind,
) -> (String, usize, usize) {
    let open = format!("```{}\n", kind.info_string());
    let selected = &text[lo..hi];
    let inner = if selected.is_empty() {
        "code here"
    } else {
        selected
    };
    let start = lo + open.len();
    let end = start + inner.len();
    (
        format!("{}{}{}\n```{}", &text[..lo], open, inner, &text[hi..]),
        start,
        end,
    )
}
