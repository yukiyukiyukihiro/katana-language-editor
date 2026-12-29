use std::collections::HashSet;
use std::path::Path;

const MIN_INVENTORY_COLUMNS: usize = 4;

pub(super) fn parse_inventory_columns(trimmed: &str) -> Result<Vec<&str>, String> {
    let columns: Vec<&str> = trimmed
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect();
    if columns.len() < MIN_INVENTORY_COLUMNS {
        return Err(format!(
            "invalid source inventory row, expected >={MIN_INVENTORY_COLUMNS} columns: {trimmed}"
        ));
    }
    Ok(columns)
}

pub(super) fn validate_requirement_rows(
    requirement_rows: &[String],
    status: &str,
    file: &str,
    matrix_feature_ids: &HashSet<String>,
) -> Result<(), String> {
    if requirement_rows.is_empty() && !status.contains("historical planned path is not evidence") {
        return Err(format!(
            "source inventory row has no mapped requirement rows: {file}"
        ));
    }
    if let Some(unknown_id) = requirement_rows
        .iter()
        .find(|row_id| !matrix_feature_ids.contains(*row_id))
    {
        return Err(format!(
            "mapped requirement rows contain undefined feature id '{unknown_id}' in {file}"
        ));
    }
    Ok(())
}

pub(super) fn normalize_path(raw: &str, repo_root: &Path) -> String {
    let trimmed = raw.trim().trim_matches('`');
    let path = Path::new(trimmed);
    if !path.is_absolute() {
        return normalized(path);
    }
    path.strip_prefix(repo_root)
        .map_or_else(|_| normalized(path), normalized)
}

fn normalized(path: impl AsRef<Path>) -> String {
    path.as_ref()
        .to_string_lossy()
        .replace('\\', "/")
        .trim_start_matches("./")
        .to_string()
}

pub(super) fn parse_backticked_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = text;
    while let Some(start) = current.find('`') {
        current = &current[start + 1..];
        let Some(end) = current.find('`') else {
            break;
        };
        let token = current[..end].trim();
        if !token.is_empty() {
            tokens.push(token.to_string());
        }
        current = &current[end + 1..];
    }
    tokens
}
