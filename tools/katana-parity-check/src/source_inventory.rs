use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use crate::{
    baseline::AUDIT_DOCUMENT,
    matrix,
    source_inventory_doc::{SourceInventoryDocument, SourceInventoryRow},
    source_inventory_features::SourceInventoryFeatureMap,
    source_inventory_importance::INVENTORY_IMPORTANCE,
    source_inventory_repo::SourceInventoryRepo,
};

pub(crate) struct SourceInventoryAudit;

impl SourceInventoryAudit {
    pub(crate) fn validate() -> Result<(), String> {
        let repo_root = SourceInventoryRepo::resolve_katana_repo()?;
        let matrix_feature_ids = collect_matrix_feature_ids();
        let requirement_ids =
            SourceInventoryDocument::parse_source_inventory_feature_ids(AUDIT_DOCUMENT)?;
        SourceInventoryFeatureMap::validate_feature_id_sets(&matrix_feature_ids, &requirement_ids)?;

        let expected_inventory = SourceInventoryRepo::collect_expected_inventory(&repo_root)?;
        let documented_inventory = SourceInventoryDocument::parse_source_inventory(
            AUDIT_DOCUMENT,
            &repo_root,
            &matrix_feature_ids,
        )?;
        validate_inventory_scope(&expected_inventory, &documented_inventory)?;
        SourceInventoryFeatureMap::validate_feature_coverage(
            &matrix_feature_ids,
            &documented_inventory,
        )?;
        validate_important_function_coverage(&repo_root, &documented_inventory)?;

        Ok(())
    }
}

fn collect_matrix_feature_ids() -> HashSet<String> {
    matrix::FEATURES
        .iter()
        .map(|feature| feature.id.to_string())
        .collect()
}

fn validate_inventory_scope(
    expected_inventory: &HashMap<String, Vec<String>>,
    documented_inventory: &HashMap<String, SourceInventoryRow>,
) -> Result<(), String> {
    for file in expected_inventory.keys() {
        if !documented_inventory.contains_key(file) {
            return Err(format!(
                "missing source inventory row for required file: {file}"
            ));
        }
    }

    for file in documented_inventory.keys() {
        if !expected_inventory.contains_key(file) {
            return Err(format!(
                "source inventory contains unknown file outside required scope: {file}"
            ));
        }
    }

    Ok(())
}

fn validate_important_function_coverage(
    repo_root: &Path,
    documented_inventory: &HashMap<String, SourceInventoryRow>,
) -> Result<(), String> {
    for &(file, required_functions) in INVENTORY_IMPORTANCE {
        let documented_functions = documented_inventory
            .get(file)
            .ok_or_else(|| format!("important source inventory file is not listed: {file}"))?;

        if documented_functions.integration_functions.is_empty() {
            return Err(format!(
                "important source inventory row must declare at least one integration function: {file}"
            ));
        }

        let path = repo_root.join(file);
        let source = SourceInventoryRepo::read_file(&path)?;
        let actual_functions = SourceInventoryRepo::collect_fn_names(&source);
        let documented_functions = &documented_functions.integration_functions;
        validate_documented_functions_exist(file, documented_functions, &actual_functions)?;
        validate_required_function_coverage(file, required_functions, documented_functions)?;
        validate_required_functions_exist(file, required_functions, &actual_functions)?;
    }

    Ok(())
}

fn validate_documented_functions_exist(
    file: &str,
    documented_functions: &[String],
    actual_functions: &[String],
) -> Result<(), String> {
    for documented_fn in documented_functions {
        if !actual_functions.contains(documented_fn) {
            return Err(format!(
                "source inventory function {documented_fn} does not exist in {file}"
            ));
        }
    }
    Ok(())
}

fn validate_required_function_coverage(
    file: &str,
    required_functions: &[&str],
    documented_functions: &[String],
) -> Result<(), String> {
    if required_functions
        .iter()
        .any(|name| documented_functions.iter().any(|actual| actual == name))
    {
        return Ok(());
    }

    Err(format!(
        "source inventory for {file} must include one of: {}",
        required_functions.join(", "),
    ))
}

fn validate_required_functions_exist(
    file: &str,
    required_functions: &[&str],
    actual_functions: &[String],
) -> Result<(), String> {
    for required_fn in required_functions {
        if !actual_functions.iter().any(|actual| actual == required_fn) {
            return Err(format!(
                "required verification function {required_fn} is missing from source: {file}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "source_inventory_tests.rs"]
mod tests;
