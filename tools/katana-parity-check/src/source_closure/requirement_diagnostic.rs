use std::path::Path;

mod analysis;
mod breadcrumb_route;
mod checkout;
pub(super) mod collapse_relation;
mod document_update;
mod envelope;
mod exact_no_action_branch;
pub(super) mod file_command_route;
pub(super) use file_command_route::{
    COMMAND_SOURCE_SHA256, capture_command_source, file_command_reference_route,
};
mod image_ingest_route;
mod inputs;
mod layout_route;
mod no_branch_reference;
mod output;
mod preview_side_rail;
mod problems_panel;
mod reviewed_source;
mod root;
mod route_syntax;
mod scroll_lifecycle;
mod source_address_route;
mod source_scan;
mod tab_activation_route;
pub(super) use tab_activation_route::{
    NAV, NEXT_NAV_START, PREVIOUS_NAV_START, reviewed_tab_activation_candidates,
};
mod tab_drag_route;
pub(super) use tab_drag_route::{
    REORDER_START, SAME_SLOT_TRANSFER_START, SAME_SLOT_UNGROUP_START, drag_route_id,
    reference_tab_drag_candidates, reviewed_tab_drag_candidates,
};
mod tab_group_popup_route;
pub(super) use tab_group_popup_route::reviewed_popup_candidates;
mod tab_menu_route;
pub(super) use tab_menu_route::{
    RESTORE_OFFER_LINES, TRAILING_CLOSE, TRAILING_UNPIN, reviewed_bulk_close_candidate,
    reviewed_tab_menu_candidates,
};
mod task_toggle_route;
mod theme_refresh;
pub(super) mod toggle_collapse;
mod workspace_search_route;

use checkout::verify_checkout;
use envelope::DiagnosticEnvelope;
use output::{validate_output_location, write_new_json};

use super::operational_cli::CliOptions;
const DIAGNOSTIC_SCHEMA: &str = "requirement-binding-diagnostic-v1";

pub(super) fn audit_requirement_bindings(options: &CliOptions) -> Result<(), String> {
    options.reject_unknown(&["katana-repo", "output"])?;
    let katana_repo = options.one("katana-repo")?;
    let output_arg = options.one("output")?;
    let katana_root = super::operational_paths::canonical_dir(katana_repo, "KatanA")?;
    let output = Path::new(output_arg);
    verify_checkout(&katana_root)?;
    validate_output_location(output, &katana_root)?;
    let checked = inputs::read(&katana_root)?;
    let captured = analysis::capture_source(&katana_root, checked)?;
    let envelope = DiagnosticEnvelope::collect(&katana_root, captured)?;
    write_new_json(output, &envelope)
}

#[cfg(test)]
pub(in crate::source_closure) fn reference_seed_paths(
    root: &std::path::Path,
) -> Result<Vec<String>, String> {
    Ok(inputs::read(root)?.paths)
}

#[cfg(test)]
pub(in crate::source_closure) fn reference_queue_state(
    root: &std::path::Path,
) -> Result<crate::source_closure::scan_state::ScanState, String> {
    Ok(source_scan::capture(root, inputs::read(root)?.paths)?.state)
}

#[cfg(test)]
#[path = "requirement_diagnostic_tests.rs"]
mod tests;
