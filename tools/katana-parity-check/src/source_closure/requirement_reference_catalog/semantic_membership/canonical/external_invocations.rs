use super::super::typed_facts::{FactEvidence, TypedIdentity};
use super::{explicit_symbol, identity};
use crate::source_closure::{
    external_ui_dependency::qualified_call_anchors,
    operational_input::FIXED_KATANA_REVISION,
    requirement_reference_catalog::model::{
        Catalog, FileIdentity, Occurrence, ReferenceKind, RequirementRow,
    },
    source_anchor::typed_context::TypedAnchor,
};
use std::collections::BTreeMap;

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
        let Some((symbol, file)) = referenced_call_source(occurrence) else {
            continue;
        };
        let occurrence_identity = occurrence_identity(occurrence)?;
        if !definitions.iter().any(|definition| {
            definition.row_identity == row_identity
                && definition.occurrence_identity == occurrence_identity
        }) {
            continue;
        }
        let anchors = lookup_calls(file, sources, calls)?;
        facts.extend(
            anchors
                .iter()
                .filter(|anchor| anchor.name == symbol)
                .map(|anchor| {
                    invocation_identity(
                        file,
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

fn referenced_call_source(occurrence: &Occurrence) -> Option<(&str, &FileIdentity)> {
    if occurrence.kind != ReferenceKind::FileAndSymbol {
        return None;
    }
    explicit_symbol(occurrence).zip(occurrence.file.as_ref())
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
