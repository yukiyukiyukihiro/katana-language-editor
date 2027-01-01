use super::{
    GenericInteractionMapping, inspect_reviewed_search,
    reviewed_tab_popup::inspect_reviewed_tab_popup, reviewed_text_edit::inspect_reviewed_text_edit,
    validation,
};
use crate::source_closure::{
    artifact_model::{ActionOriginsArtifact, BranchCatalogArtifact, SourceClosureArtifact},
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    external_ui_dependency::{EditorInputRegistryProof, RegistryInputSourceProof},
};
use serde::Serialize;

mod active_collapse;
#[path = "reviewed_context_authoring.rs"]
mod context_authoring;
#[path = "reviewed_context_clipboard.rs"]
mod context_clipboard;
#[path = "reviewed_context_format.rs"]
mod context_format;
#[path = "reviewed_context_save.rs"]
mod context_save;
#[path = "reviewed_diagnostic_panel_toggle.rs"]
mod diagnostic_panel_toggle;
#[path = "reviewed_diagnostic_quickfix.rs"]
mod diagnostic_quickfix;
mod document_dirty_refresh;
#[path = "reviewed_document_search_navigation.rs"]
mod document_search_navigation;
mod markdown_jump;
#[path = "reviewed_problems_panel.rs"]
mod problems_panel;
#[path = "reviewed_source_address.rs"]
mod source_address;
#[path = "reviewed_source_range.rs"]
mod source_range;
mod source_row;
pub(in crate::source_closure) mod source_selection;
#[path = "reviewed_status_message.rs"]
mod status_message;

use source_row::{SourceRow, row};

#[derive(Serialize)]
pub(in crate::source_closure) struct ReviewedMappingCatalog {
    schema: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    katana_revision: String,
    source_candidates_fingerprint: String,
    source_candidate_count: usize,
    reviewed_count: usize,
    unreviewed_count: usize,
    source_table: Vec<SourceRow>,
    status_message_source: status_message::StatusMessageSource,
    problems_panel_source: problems_panel::ProblemsPanelSource,
    #[serde(skip_serializing_if = "Option::is_none")]
    clipboard_registry_source: Option<RegistryInputSourceProof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ime_registry_source: Option<RegistryInputSourceProof>,
    mapping_fragment: GenericInteractionMapping,
}

pub(in crate::source_closure) fn inspect_reviewed_catalog(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    sources: &[(&str, &str, &str)],
    editor_input: Option<EditorInputRegistryProof>,
    closure: &SourceClosureArtifact,
    read_sdk: impl FnOnce(&str) -> Result<Vec<u8>, String>,
) -> Result<ReviewedMappingCatalog, String> {
    let fragments = collect_fragments(evidence, branches, actions, sources, closure, read_sdk)?;
    let ime_mapping = editor_input
        .as_ref()
        .map(|_| super::reviewed_text_edit::inspect_ime_commit(evidence, branches))
        .transpose()?;
    let status_message_source = status_message::inspect(&evidence.structured.candidates, sources)?;
    let problems_panel_source = problems_panel::inspect(sources)?;
    catalog(
        evidence,
        fragments.into_iter().chain(ime_mapping),
        status_message_source,
        problems_panel_source,
        editor_input,
    )
}

fn collect_fragments(
    evidence: &CanonicalLeafBindingEvidence,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    sources: &[(&str, &str, &str)],
    closure: &SourceClosureArtifact,
    read_sdk: impl FnOnce(&str) -> Result<Vec<u8>, String>,
) -> Result<Vec<GenericInteractionMapping>, String> {
    let mut tab_mapping = inspect_reviewed_tab_popup(evidence, branches, sources)?.mapping_fragment;
    active_collapse::review_entry(&mut tab_mapping, evidence, branches, sources)?;
    Ok(vec![
        inspect_reviewed_search(evidence, branches, actions, sources)?.mapping_fragment,
        inspect_reviewed_text_edit(evidence, branches, actions, sources)?.mapping_fragment,
        tab_mapping,
        context_save::inspect(evidence, branches, sources)?,
        context_authoring::inspect(evidence, branches, sources)?,
        context_format::inspect(evidence, branches, sources)?,
        context_clipboard::inspect(evidence, branches, sources)?,
        source_address::inspect(evidence, branches, sources)?,
        diagnostic_quickfix::inspect(evidence, branches, sources)?,
        diagnostic_panel_toggle::inspect(evidence, branches, sources)?,
        document_search_navigation::inspect(evidence, branches, sources)?,
        markdown_jump::inspect(evidence, branches, sources)?,
        document_dirty_refresh::inspect(evidence, branches, actions, sources, closure, read_sdk)?,
    ])
}

fn catalog(
    evidence: &CanonicalLeafBindingEvidence,
    fragments: impl IntoIterator<Item = GenericInteractionMapping>,
    status_message_source: status_message::StatusMessageSource,
    problems_panel_source: problems_panel::ProblemsPanelSource,
    editor_input: Option<EditorInputRegistryProof>,
) -> Result<ReviewedMappingCatalog, String> {
    let mapping_fragment = merge(fragments)?;
    let (source_table, reviewed_count) = source_rows(evidence, &mapping_fragment)?;
    let source_candidate_count = source_table.len();
    let (clipboard_registry_source, ime_registry_source) = editor_input
        .map(|proof| (proof.clipboard, proof.ime))
        .unzip();
    Ok(ReviewedMappingCatalog {
        schema: "kle.reviewed-source-mapping-catalog.v1",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        katana_revision: evidence.structured.root.katana_revision.clone(),
        source_candidates_fingerprint: evidence.structured.fingerprint.clone(),
        source_candidate_count,
        reviewed_count,
        unreviewed_count: source_candidate_count - reviewed_count,
        source_table,
        status_message_source,
        problems_panel_source,
        clipboard_registry_source,
        ime_registry_source,
        mapping_fragment,
    })
}

fn source_rows(
    evidence: &CanonicalLeafBindingEvidence,
    mapping_fragment: &GenericInteractionMapping,
) -> Result<(Vec<SourceRow>, usize), String> {
    let entries = validation::index_entries(mapping_fragment)?;
    let candidates = validation::candidate_index(evidence)?;
    if !entries.keys().all(|key| candidates.contains_key(key)) {
        return Err(
            "reviewed mapping contains a candidate outside the checked source population".into(),
        );
    }
    let source_table = candidates
        .values()
        .map(|candidate| {
            row(
                candidate,
                entries.contains_key(candidate.identity_fingerprint.as_str()),
            )
        })
        .collect();
    Ok((source_table, entries.len()))
}

fn merge(
    fragments: impl IntoIterator<Item = GenericInteractionMapping>,
) -> Result<GenericInteractionMapping, String> {
    let mut mappings = Vec::new();
    for fragment in fragments {
        validation::validate_schema(&fragment)?;
        mappings.extend(fragment.mappings);
    }
    mappings.sort_by(|a, b| {
        a.source_candidate_fingerprint
            .cmp(&b.source_candidate_fingerprint)
    });
    Ok(GenericInteractionMapping {
        schema: validation::SCHEMA.into(),
        mappings,
    })
}
