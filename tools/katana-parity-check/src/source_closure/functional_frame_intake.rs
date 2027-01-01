mod binding_cli;
mod bulk_close;
mod model;
mod source_binding;
mod validation;

use super::operational_cli::CliOptions;
pub(super) use binding_cli::bind;
pub(super) use binding_cli::checked_binding_bytes;
pub(super) use bulk_close::bind as bind_bulk_close;
pub(super) use bulk_close::{Case as BulkCloseCase, bulk_close_candidate_input};
pub(super) use source_binding::{
    matches_active_collapse_binding, matches_markdown_jump_binding, matches_tab_position_binding,
    matches_tab_reorder_binding, matches_tab_ungroup_binding, matches_text_commit_binding,
};
use std::path::Path;

#[derive(serde::Deserialize)]
struct IndexHeader {
    schema: String,
}

pub(super) fn validate(options: &CliOptions) -> Result<(), String> {
    use super::consumer_artifact_intake::files::{safe_file, safe_root};
    let root = safe_root(Path::new(options.one("artifact-dir")?))?;
    let path = safe_file(
        &root,
        "functional-stage-index.json",
        "functional stage index",
    )?;
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    let header: IndexHeader = decode(&bytes)?;
    let intake = validation::Intake::new(&root);
    match header.schema.as_str() {
        model::INDEX => intake.validate(decode(&bytes)?),
        validation::markdown_jump::MarkdownJumpIndex::SCHEMA => {
            intake.validate_markdown_jump(&decode(&bytes)?).map(|_| ())
        }

        schema if validation::reorder::TabReorderIndex::case_for_schema(schema).is_some() => {
            intake.validate_reorder(&decode(&bytes)?)
        }
        validation::DeferredIndex::SCHEMA
        | validation::DeferredIndex::SCHEMA_WITH_EFFECT
        | validation::DeferredIndex::SCHEMA_EXPANSION
        | validation::DeferredIndex::SCHEMA_CLEAR_ACTIVE
        | validation::DeferredIndex::SCHEMA_PRESERVE_OUTSIDE_ACTIVE => {
            intake.validate_deferred(&decode(&bytes)?)
        }
        _ => Err("invalid functional stage index header".into()),
    }
}

fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    serde_json::from_slice(bytes)
        .map_err(|error| format!("functional stage index is invalid: {error}"))
}

#[cfg(test)]
#[path = "functional_frame_intake/tests.rs"]
mod tests;
