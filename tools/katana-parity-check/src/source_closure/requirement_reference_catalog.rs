#[path = "requirement_reference_catalog/declaration_context.rs"]
pub(in crate::source_closure) mod declaration_context;
#[path = "requirement_reference_catalog/declarations.rs"]
mod declarations;
#[path = "requirement_reference_catalog/embedded_inputs.rs"]
mod embedded_inputs;
#[path = "requirement_reference_catalog/generation.rs"]
mod generation;
#[path = "requirement_reference_catalog/line_ranges.rs"]
mod line_ranges;
#[path = "requirement_reference_catalog/model.rs"]
pub(in crate::source_closure) mod model;
#[path = "requirement_reference_catalog/reference_selector.rs"]
mod reference_selector;
#[path = "requirement_reference_catalog/row_selection.rs"]
mod row_selection;
#[path = "requirement_reference_catalog/rows.rs"]
pub(in crate::source_closure) mod rows;
#[path = "requirement_reference_catalog/selection.rs"]
mod selection;
#[path = "requirement_reference_catalog/semantic_membership.rs"]
pub(in crate::source_closure) mod semantic_membership;
#[path = "requirement_reference_catalog/source_text.rs"]
pub(in crate::source_closure) mod source_text;
#[path = "requirement_reference_catalog/sources.rs"]
mod sources;
#[cfg(test)]
#[path = "requirement_reference_catalog/tests.rs"]
pub(in crate::source_closure) mod tests;
#[path = "requirement_reference_catalog/validation.rs"]
mod validation;

use super::operational_cli::CliOptions;

pub(super) fn emit(options: &CliOptions) -> Result<(), String> {
    generation::emit(options)
}

pub(super) fn validate(options: &CliOptions) -> Result<(), String> {
    validation::validate(options)
}

pub(super) fn emit_memberships(options: &CliOptions) -> Result<(), String> {
    semantic_membership::emit(options)
}

pub(super) fn validate_memberships(options: &CliOptions) -> Result<(), String> {
    semantic_membership::validate(options)
}
#[path = "requirement_reference_catalog/artifact_root.rs"]
mod artifact_root;
