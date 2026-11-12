use super::super::typed_facts::{FactEvidence, TypedIdentity};
use super::{explicit_symbol, identity};
use crate::source_closure::{
    external_ui_dependency::qualified_call_anchors,
    fingerprint::sha256_hex,
    operational_input::FIXED_KATANA_REVISION,
    requirement_reference_catalog::model::{
        Catalog, FileIdentity, Occurrence, ReferenceKind, RequirementRow,
    },
    source_anchor::typed_context::TypedAnchor,
};
use std::{borrow::Cow, collections::BTreeMap};

#[path = "external_invocation_scopes.rs"]
mod scopes;
pub(in crate::source_closure::requirement_reference_catalog::semantic_membership::canonical) use scopes::scopes_match;

pub(in crate::source_closure::requirement_reference_catalog::semantic_membership::canonical) fn invocations(
    refs: &Catalog,
    definitions: &FactEvidence<TypedIdentity>,
    sources: &[(&str, &str, &str)],
) -> Result<FactEvidence<TypedIdentity>, String> {
    let FactEvidence::Captured { facts: definitions } = definitions else {
        return Ok(FactEvidence::NotCaptured {
            reason: "external_invocation_authority_unavailable".into(),
        });
    };
    let mut calls = BTreeMap::new();
    let mut facts = Vec::new();
    for row in &refs.rows {
        append_row(row, definitions, sources, &mut calls, &mut facts)?;
    }
    Ok(FactEvidence::Captured { facts })
}

fn append_row(
    row: &RequirementRow,
    definitions: &[TypedIdentity],
    sources: &[(&str, &str, &str)],
    calls: &mut BTreeMap<String, Vec<TypedAnchor>>,
    facts: &mut Vec<TypedIdentity>,
) -> Result<(), String> {
    let row_identity = identity::digest("kle.stage-b.row-full-identity.v1", row)?;
    for occurrence in &row.occurrences {
        let Some((symbol, file)) = referenced_call_source(row, occurrence) else {
            continue;
        };
        let occurrence_identity = occurrence_identity(occurrence)?;
        if !definitions.iter().any(|definition| {
            definition.row_identity == row_identity
                && definition.occurrence_identity == occurrence_identity
        }) {
            continue;
        }
        let anchors = lookup_calls(file.as_ref(), sources, calls)?;
        facts.extend(
            anchors
                .iter()
                .filter(|anchor| anchor.name == symbol)
                .map(|anchor| {
                    invocation_identity(
                        file.as_ref(),
                        &row_identity,
                        &occurrence_identity,
                        occurrence.ordinal,
                        anchor,
                    )
                }),
        );
    }
    Ok(())
}

fn referenced_call_source<'a>(
    row: &'a RequirementRow,
    occurrence: &'a Occurrence,
) -> Option<(&'a str, Cow<'a, FileIdentity>)> {
    if let Some(file) = reviewed_cursor_source(row, occurrence) {
        return Some(("TextEdit::show", Cow::Owned(file)));
    }
    let file = match occurrence.kind {
        ReferenceKind::FileAndSymbol => occurrence.file.as_ref(),
        ReferenceKind::Symbol => reviewed_tab_source(row, occurrence),
        _ => None,
    };
    explicit_symbol(occurrence).zip(file.map(Cow::Borrowed))
}

const TAB_REQUIREMENT: &str = "text.tab-not-editor-indent";
const TAB_ROW_SHA256: &str =
    "sha256:aeb7d4ffa1840f766e6945d210241bd619569efd06af8000f4123c35a571765d";
const TAB_CALL_ORDINAL: usize = 4;
const TAB_FILE_ORDINAL: usize = 1;
const EDITOR_FILE: &str = "crates/katana-ui/src/views/panels/editor/text_edit.rs";
const EDITOR_FILE_SHA256: &str =
    "sha256:e7de8b50b6026e9bd1b02018c95c7b2d5a42be0319f00c3b5d19b294e0b2bf71";
const CURSOR_REQUIREMENT: &str = "text.cursor-navigation-family";
const CURSOR_ROW_SHA256: &str =
    "sha256:b40135b70913a066a5c0487fe66d228a9988a66cbdb264e775ce002620605524";
const CURSOR_EDITOR_ORDINAL: usize = 1;

fn reviewed_cursor_source(row: &RequirementRow, occurrence: &Occurrence) -> Option<FileIdentity> {
    (row.requirement_id == CURSOR_REQUIREMENT
        && sha256_hex(row.raw_row.as_bytes()) == CURSOR_ROW_SHA256
        && occurrence.ordinal == CURSOR_EDITOR_ORDINAL
        && occurrence.kind == ReferenceKind::Symbol
        && occurrence.content == "egui::TextEdit"
        && row.occurrences.get(CURSOR_EDITOR_ORDINAL) == Some(occurrence))
    .then(|| FileIdentity {
        path: EDITOR_FILE.into(),
        sha256: EDITOR_FILE_SHA256.into(),
    })
}

fn reviewed_tab_source<'a>(
    row: &'a RequirementRow,
    occurrence: &Occurrence,
) -> Option<&'a FileIdentity> {
    if row.requirement_id != TAB_REQUIREMENT
        || sha256_hex(row.raw_row.as_bytes()) != TAB_ROW_SHA256
        || occurrence.ordinal != TAB_CALL_ORDINAL
        || occurrence.content != "TextEdit::multiline"
        || row.occurrences.get(TAB_CALL_ORDINAL) != Some(occurrence)
    {
        return None;
    }
    let anchor = row.occurrences.get(TAB_FILE_ORDINAL)?;
    let file = anchor.file.as_ref()?;
    (anchor.kind == ReferenceKind::File
        && anchor.content == "text_edit.rs"
        && file.path == EDITOR_FILE
        && file.sha256 == EDITOR_FILE_SHA256)
        .then_some(file)
}

fn occurrence_identity(occurrence: &Occurrence) -> Result<String, String> {
    identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)
}

fn lookup_calls<'a>(
    file: &FileIdentity,
    sources: &[(&str, &str, &str)],
    calls: &'a mut BTreeMap<String, Vec<TypedAnchor>>,
) -> Result<&'a [TypedAnchor], String> {
    let (_, hash, text) = sources
        .iter()
        .find(|(path, _, _)| *path == file.path)
        .ok_or_else(|| format!("external invocation source missing: {}", file.path))?;
    if *hash != file.sha256 {
        return Err(format!(
            "external invocation source SHA differs: {}",
            file.path
        ));
    }
    let anchors = match calls.entry(file.path.clone()) {
        std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
        std::collections::btree_map::Entry::Vacant(entry) => {
            entry.insert(qualified_call_anchors(&file.path, text)?)
        }
    };
    Ok(anchors)
}

fn invocation_identity(
    file: &FileIdentity,
    row_identity: &str,
    occurrence_identity: &str,
    occurrence_ordinal: usize,
    anchor: &TypedAnchor,
) -> TypedIdentity {
    TypedIdentity {
        origin: "fixed_katana_workspace".into(),
        fixed_revision: FIXED_KATANA_REVISION.into(),
        path: file.path.clone(),
        file_sha256: file.sha256.clone(),
        row_identity: row_identity.into(),
        occurrence_identity: occurrence_identity.into(),
        occurrence_ordinal,
        anchor: anchor.clone(),
    }
}

#[cfg(test)]
#[path = "external_invocations_tests.rs"]
mod tests;
