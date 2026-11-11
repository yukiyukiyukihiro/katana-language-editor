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
    if let Some(boundary) = source.find(".rs:") {
        return classify_file_symbol(source, boundary + ".rs".len());
    }
    if source.ends_with(".rs") && valid_path(source) {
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
