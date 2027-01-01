use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

#[path = "source_inventory_doc_parsing.rs"]
mod source_inventory_doc_parsing;
use source_inventory_doc_parsing::{
    normalize_path, parse_backticked_tokens, parse_inventory_columns, validate_requirement_rows,
};

const INVENTORY_SECTION: &str = "## Source Inventory";
const INVENTORY_FEATURE_ID_SECTION: &str = "## Source Inventory Feature IDs";
const SOURCE_FILE_COLUMN: usize = 0;
const REQUIREMENT_ROWS_COLUMN: usize = 1;
const INTEGRATION_FUNCTIONS_COLUMN: usize = 2;
const STATUS_COLUMN: usize = 3;

#[derive(Default, Debug)]
pub(crate) struct SourceInventoryRow {
    pub(crate) integration_functions: Vec<String>,
    pub(crate) feature_ids: Vec<String>,
}

pub(crate) struct SourceInventoryDocument;

impl SourceInventoryDocument {
    pub(crate) fn parse_source_inventory(
        document: &str,
        repo_root: &Path,
        matrix_feature_ids: &HashSet<String>,
    ) -> Result<HashMap<String, SourceInventoryRow>, String> {
        let mut in_section = false;
        let mut rows = HashMap::new();

        for line in document.lines() {
            if line.starts_with(INVENTORY_SECTION) {
                in_section = true;
                continue;
            }
            if !in_section {
                continue;
            }
            if line.starts_with("## ") {
                break;
            }

            let Some(row) = parse_inventory_row(line, repo_root, matrix_feature_ids)? else {
                continue;
            };
            rows.insert(row.file, row.inventory);
        }

        if rows.is_empty() {
            return Err("source inventory table is empty or missing".to_string());
        }

        Ok(rows)
    }

    pub(crate) fn parse_source_inventory_feature_ids(
        document: &str,
    ) -> Result<HashSet<String>, String> {
        let mut in_section = false;
        let mut ids = HashSet::new();

        for line in document.lines() {
            if line.starts_with(INVENTORY_FEATURE_ID_SECTION) {
                in_section = true;
                continue;
            }
            if !in_section {
                continue;
            }
            if line.starts_with("## ") {
                break;
            }

            for token in parse_backticked_tokens(line) {
                ids.insert(token);
            }
        }

        if ids.is_empty() {
            return Err("source inventory feature-id section is missing or empty".to_string());
        }

        Ok(ids)
    }
}

struct ParsedInventoryRow {
    file: String,
    inventory: SourceInventoryRow,
}

fn parse_inventory_row(
    line: &str,
    repo_root: &Path,
    matrix_feature_ids: &HashSet<String>,
) -> Result<Option<ParsedInventoryRow>, String> {
    let trimmed = line.trim();
    if !trimmed.starts_with('|') || trimmed.contains("---") || trimmed.contains("File") {
        return Ok(None);
    }
    let columns = parse_inventory_columns(trimmed)?;
    let file = normalize_path(columns[SOURCE_FILE_COLUMN], repo_root);
    if file.is_empty() {
        return Ok(None);
    }
    let integration_functions = parse_backticked_tokens(columns[INTEGRATION_FUNCTIONS_COLUMN]);
    let requirement_rows = parse_backticked_tokens(columns[REQUIREMENT_ROWS_COLUMN]);
    validate_requirement_rows(
        &requirement_rows,
        columns[STATUS_COLUMN],
        &file,
        matrix_feature_ids,
    )?;

    Ok(Some(ParsedInventoryRow {
        file,
        inventory: SourceInventoryRow {
            integration_functions,
            feature_ids: requirement_rows,
        },
    }))
}

#[cfg(test)]
#[path = "source_inventory_doc_tests.rs"]
mod tests;
