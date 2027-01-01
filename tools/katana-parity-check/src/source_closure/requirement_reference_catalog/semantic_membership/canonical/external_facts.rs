use super::{
    admission_witness::CaptureWitnessEvidence,
    identity,
    typed_facts::{FactEvidence, TypedIdentity},
};
use crate::source_closure::{
    external_ui_dependency::{
        self, CursorSourceSpan, FIXED_EGUI_ARCHIVE_SHA256, FIXED_EGUI_LOCK_SHA256,
        RegistrySyntaxFact,
    },
    fingerprint::sha256_hex,
    operational_input::{EvidenceRef, FIXED_KATANA_REVISION},
    requirement_reference_catalog::model::{Catalog, Occurrence, ReferenceKind, RequirementRow},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[path = "external_constructions.rs"]
mod external_constructions;
pub(super) use external_constructions::tab_filter_constructions;

#[path = "external_invocations.rs"]
mod external_invocations;
pub(super) use external_invocations::{invocations, scopes_match};

const LOCK_PATH: &str = "provenance/external-ui/KatanA-Cargo.lock";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ExternalSourceWitness {
    pub(super) lock: Vec<u8>,
    pub(super) archive: Vec<u8>,
}

pub(super) fn cursor_entry(
    external: Option<&ExternalSourceWitness>,
    witness: &CaptureWitnessEvidence,
) -> Result<Vec<CursorSourceSpan>, String> {
    let Some(source) = external else {
        return Ok(Vec::new());
    };
    let mut spans = external_ui_dependency::captured_cursor_entry(&source.lock, &source.archive)?;
    spans.extend(external_ui_dependency::verified_epaint_cursor_spans(
        &source.lock,
        external_evidence(witness),
    )?);
    Ok(spans)
}

pub(super) fn validate_cursor_entry(
    facts: &[CursorSourceSpan],
    external: Option<&ExternalSourceWitness>,
    witness: &CaptureWitnessEvidence,
) -> Result<(), String> {
    let mut expected = if external.is_some_and(|source| {
        sha256_hex(&source.archive) == FIXED_EGUI_ARCHIVE_SHA256
            && sha256_hex(&source.lock) == FIXED_EGUI_LOCK_SHA256
    }) {
        external_ui_dependency::reviewed_cursor_source()
    } else {
        Vec::new()
    };
    if let Some(source) = external {
        expected.extend(external_ui_dependency::verified_epaint_cursor_spans(
            &source.lock,
            external_evidence(witness),
        )?);
    }
    if facts != expected {
        return Err("reviewed cursor entry source differs from the registry witness".into());
    }
    Ok(())
}

pub(super) fn definitions(
    refs: &Catalog,
    witness: &CaptureWitnessEvidence,
    external: Option<&ExternalSourceWitness>,
) -> Result<FactEvidence<TypedIdentity>, String> {
    let evidence = external_evidence(witness);
    let archive = unique_entry(evidence, external_ui_dependency::is_archive_evidence_path)?;
    match (archive, external) {
        (None, None) => Ok(FactEvidence::NotCaptured {
            reason: "external_definition_authority_unavailable".into(),
        }),
        (Some(entry), Some(external)) => capture_definitions(refs, evidence, entry, external),
        _ => Err("external source witness differs from captured archive provenance".into()),
    }
}

fn external_evidence(witness: &CaptureWitnessEvidence) -> &[EvidenceRef] {
    match witness {
        CaptureWitnessEvidence::Captured { witness } => {
            &witness.input.root.evidence.katana_external_ui
        }
        CaptureWitnessEvidence::NotCaptured { .. } => &[],
    }
}

fn capture_definitions(
    refs: &Catalog,
    evidence: &[EvidenceRef],
    archive: &EvidenceRef,
    external: &ExternalSourceWitness,
) -> Result<FactEvidence<TypedIdentity>, String> {
    let lock = unique_entry(evidence, |path| {
        path.strip_prefix("evidence/").unwrap_or(path) == LOCK_PATH
    })?
    .ok_or("missing fixed external UI Cargo.lock evidence")?;
    if sha256_hex(&external.lock) != lock.sha256 || lock.sha256 != refs.cargo_lock_sha256 {
        return Err("external source witness differs from fixed Cargo.lock evidence".into());
    }
    if sha256_hex(&external.archive) != archive.sha256 {
        return Err("external source witness differs from archive evidence SHA-256".into());
    }
    let definitions =
        external_ui_dependency::captured_definitions(&external.lock, &external.archive)?;
    let mut facts = Vec::new();
    for row in &refs.rows {
        append_definitions(row, &definitions, &mut facts)?;
    }
    Ok(FactEvidence::Captured { facts })
}

fn unique_entry(
    evidence: &[EvidenceRef],
    matches: impl Fn(&str) -> bool,
) -> Result<Option<&EvidenceRef>, String> {
    let mut entries = evidence.iter().filter(|entry| matches(&entry.path));
    let result = entries.next();
    if entries.next().is_some() {
        return Err("duplicate external source witness evidence".into());
    }
    Ok(result)
}

fn append_definitions(
    row: &RequirementRow,
    definitions: &BTreeMap<String, RegistrySyntaxFact>,
    facts: &mut Vec<TypedIdentity>,
) -> Result<(), String> {
    let row_identity = identity::digest("kle.stage-b.row-full-identity.v1", row)?;
    for occurrence in &row.occurrences {
        let Some(definition) =
            explicit_symbol(occurrence).and_then(|symbol| definitions.get(symbol))
        else {
            continue;
        };
        facts.push(TypedIdentity {
            origin: "fixed_katana_registry_dependency".into(),
            fixed_revision: FIXED_KATANA_REVISION.into(),
            path: definition.path.clone(),
            file_sha256: definition.file_sha256.clone(),
            row_identity: row_identity.clone(),
            occurrence_identity: identity::digest(
                "kle.stage-b.occurrence-full-identity.v1",
                occurrence,
            )?,
            occurrence_ordinal: occurrence.ordinal,
            anchor: definition.anchor.clone(),
        });
    }
    Ok(())
}

fn explicit_symbol(occurrence: &Occurrence) -> Option<&str> {
    let content = occurrence.content.as_str();
    let symbol = match occurrence.kind {
        ReferenceKind::Symbol => content,
        ReferenceKind::FileAndSymbol if occurrence.authenticated_files().next().is_some() => {
            content.split_once(".rs:")?.1
        }
        _ => return None,
    };
    Some(symbol.strip_prefix("egui::").unwrap_or(symbol))
}
