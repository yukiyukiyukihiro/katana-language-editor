use std::{fs, path::Path};

use super::context_menu_contract_types::ContextMenuContractLeaf;

#[path = "context_menu_contract_gate.rs"]
mod context_menu_contract_gate;
#[path = "context_menu_contract_host_e2e_markers.rs"]
mod context_menu_contract_host_e2e_markers;
#[path = "context_menu_contract_source_scan.rs"]
mod context_menu_contract_source_scan;

use context_menu_contract_host_e2e_markers::{
    PROHIBITED_SOURCE_MARKERS, RUNTIME_RECORD_MARKERS, RUNTIME_SCOPE_MARKERS, TEST_ROUTE_MARKERS,
    TEST_SCOPE_MARKERS,
};

pub(super) struct ContextMenuHostE2eValidator;

impl ContextMenuHostE2eValidator {
    pub(super) fn validate(leaves: &[ContextMenuContractLeaf], root: &Path) -> Result<(), String> {
        let test_source = Self::read_leaf_source(leaves, root, true)?;
        let runtime_source = Self::read_leaf_source(leaves, root, false)?;
        Self::validate_test_scope(&test_source)?;
        Self::validate_runtime_scope(&runtime_source)?;
        context_menu_contract_gate::validate_just_gate(root)
    }

    fn read_leaf_source(
        leaves: &[ContextMenuContractLeaf],
        root: &Path,
        is_test: bool,
    ) -> Result<String, String> {
        let leaf = leaves
            .first()
            .ok_or_else(|| "context-menu structural inventory is empty".to_string())?;
        let path = if is_test {
            leaf.host_e2e_test_source_path
        } else {
            leaf.host_e2e_runtime_source_path
        };
        let kind = if is_test { "test" } else { "runtime" };
        fs::read_to_string(root.join(path))
            .map_err(|_| format!("missing ContextMenu host E2E {kind} source: {path}"))
    }

    fn validate_test_scope(source: &str) -> Result<(), String> {
        Self::reject_prohibited_source(source, "ContextMenu host E2E test")?;
        let code = context_menu_contract_source_scan::code_only(source);
        Self::require_markers(&code, TEST_SCOPE_MARKERS, "ContextMenu host E2E test")?;
        Self::require_markers(&code, TEST_ROUTE_MARKERS, "ContextMenu host E2E test")
    }

    fn validate_runtime_scope(source: &str) -> Result<(), String> {
        Self::reject_prohibited_source(source, "ContextMenu host E2E runtime")?;
        let code = context_menu_contract_source_scan::code_only(source);
        Self::require_markers(&code, RUNTIME_SCOPE_MARKERS, "ContextMenu host E2E runtime")?;
        Self::require_markers(
            &code,
            RUNTIME_RECORD_MARKERS,
            "ContextMenu host E2E runtime",
        )
    }

    fn require_markers(
        source: &str,
        requirements: &[(&str, &str)],
        scope: &str,
    ) -> Result<(), String> {
        for &(description, marker) in requirements {
            if !source.contains(marker) {
                return Err(format!("{scope} is missing {description}: {marker:?}"));
            }
        }
        Ok(())
    }

    fn reject_prohibited_source(source: &str, scope: &str) -> Result<(), String> {
        let code = context_menu_contract_source_scan::code_only(source);
        reject_prohibited_markers(&code, scope)
    }
}

fn reject_prohibited_markers(code: &str, scope: &str) -> Result<(), String> {
    for &(description, marker) in PROHIBITED_SOURCE_MARKERS {
        if code.contains(marker) {
            return Err(format!(
                "{scope} contains prohibited {description}: {marker:?}"
            ));
        }
    }
    Ok(())
}
