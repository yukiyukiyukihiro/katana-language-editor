use super::CandidateKind;

pub(super) fn classify(source: &str) -> CandidateKind {
    if let Some(directory) = source
        .strip_suffix("/**/")
        .or_else(|| source.strip_suffix("/**"))
    {
        return if valid_path(directory) {
            CandidateKind::Directory
        } else {
            CandidateKind::Unknown
        };
    }
    if line_range_selector(source).is_some() {
        return CandidateKind::FileLineRange;
    }
    if let Some(boundary) = source.find(".rs:") {
        return classify_file_symbol(source, boundary + ".rs".len());
    }
    if (source.ends_with(".rs") && valid_path(source))
        || (source.ends_with('}') && explicit_braced_file_paths(source).is_some())
    {
        return CandidateKind::File;
    }
    if source.contains("::") {
        return if source.split("::").all(valid_identifier) {
            CandidateKind::SymbolCandidate
        } else {
            CandidateKind::Unknown
        };
    }
    CandidateKind::Unknown
}

pub(in crate::source_closure) fn line_range_selector(source: &str) -> Option<(&str, usize, usize)> {
    let boundary = source.find(".rs:")? + ".rs".len();
    let (path, suffix) = source.split_at(boundary);
    let (first, last) = suffix.strip_prefix(':')?.split_once('-')?;
    if !valid_path(path) || path.contains(['{', '}', ',']) {
        return None;
    }
    let first = parse_line(first)?;
    let last = parse_line(last)?;
    (first <= last).then_some((path, first, last))
}

pub(in crate::source_closure) fn explicit_braced_file_paths(source: &str) -> Option<Vec<String>> {
    let (prefix, members) = source.strip_suffix('}')?.split_once('{')?;
    if !plain_relative_path(prefix.strip_suffix('/')?) {
        return None;
    }
    let members = members.split(',').collect::<Vec<_>>();
    if members.len() < 2
        || members
            .iter()
            .any(|member| !member.ends_with(".rs") || !plain_relative_path(member))
    {
        return None;
    }
    let unique = members.iter().collect::<std::collections::BTreeSet<_>>();
    if unique.len() != members.len() {
        return None;
    }
    Some(
        members
            .into_iter()
            .map(|member| format!("{prefix}{member}"))
            .collect(),
    )
}

fn plain_relative_path(value: &str) -> bool {
    value.split('/').all(|part| {
        !matches!(part, "" | "." | "..")
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
    })
}

fn parse_line(value: &str) -> Option<usize> {
    if value.starts_with('0') || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn classify_file_symbol(source: &str, file_end: usize) -> CandidateKind {
    let (file, suffix) = source.split_at(file_end);
    let symbol = suffix
        .strip_prefix("::")
        .or_else(|| suffix.strip_prefix(':'));
    if valid_path(file) && symbol.is_some_and(|value| value.split("::").all(valid_identifier)) {
        CandidateKind::FileAndSymbol
    } else {
        CandidateKind::Unknown
    }
}

fn valid_path(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_alphanumeric() || "_-./{},".contains(character))
        && brace_depth(value).is_some_and(|depth| depth == 0)
}

fn valid_identifier(value: &str) -> bool {
    let mut characters = value.chars();
    characters
        .next()
        .is_some_and(|first| first.is_alphabetic() || first == '_')
        && characters.all(|character| character.is_alphanumeric() || character == '_')
}

fn brace_depth(value: &str) -> Option<usize> {
    let mut depth = 0usize;
    for character in value.chars() {
        match character {
            '{' => depth += 1,
            '}' if depth > 0 => depth -= 1,
            '}' => return None,
            _ => {}
        }
    }
    (depth == 0).then_some(depth)
}
