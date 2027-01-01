use std::collections::BTreeMap;

use serde::Serialize;
#[cfg(test)]
use serde_json::Value;

use super::{
    ast::Ast,
    identity,
    model::{
        CanonicalUse, DraftSchema, DraftUse, Execution, FileCommandPopulationV1,
        OrderedRegistration, ProfileAuthentication, RawT3RouteRef, SelectionProgramProof,
        SourceError, SourceParents, SourceSaveDraftV1,
    },
    pins, population, registration, requirement, save_route, selection,
};
use crate::source_closure::{
    fingerprint::{sha256_hex, sha256_raw_hex},
    requirement_binding::RequirementBindingResult,
    source_action_binding::SourceActionBindingReport,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

pub(super) struct VerifiedSourceBytes {
    files: BTreeMap<&'static str, String>,
}

impl VerifiedSourceBytes {
    pub(super) fn load(
        mut read: impl FnMut(&str) -> Result<Vec<u8>, String>,
    ) -> Result<Self, SourceError> {
        let files = pins::FILES
            .iter()
            .map(|&(path, expected)| {
                let bytes = read(path).map_err(SourceError::InvalidSource)?;
                if sha256_raw_hex(&bytes) != expected {
                    return Err(SourceError::InvalidSource(format!(
                        "fixed Git blob SHA mismatch: {path}"
                    )));
                }
                let text = String::from_utf8(bytes)
                    .map_err(|error| SourceError::InvalidSource(format!("{path}: {error}")))?;
                Ok((path, text))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { files })
    }

    pub(super) fn text(&self, path: &str) -> Result<&str, String> {
        self.files
            .get(path)
            .map(String::as_str)
            .ok_or_else(|| format!("unpinned source path: {path}"))
    }

    pub(super) fn ast<'a>(&'a self, path: &'a str) -> Result<Ast<'a>, String> {
        Ast::parse(path, self.text(path)?)
    }
}

pub(super) struct VerifiedSaveSource(SourceSaveDraftV1);

#[path = "source/diagnostic.rs"]
mod diagnostic;

pub(in crate::source_closure) fn diagnostic_draft(
    root: &std::path::Path,
    t2: &RequirementBindingResult,
    t3: &SourceActionBindingReport,
    structured: &StructuredLeafCandidatesReport,
    requirements: &[u8],
) -> Result<SourceSaveDraftV1, String> {
    diagnostic::draft(root, t2, t3, structured, requirements)
}

#[cfg(test)]
pub(in crate::source_closure) fn diagnostic_scanner_population(
    root: &std::path::Path,
    t3: &SourceActionBindingReport,
) -> Result<(Value, Value, String), String> {
    diagnostic::scanner_population(root, t3)
}

pub(super) fn derive_file_save_source(
    bytes: &VerifiedSourceBytes,
    t2: &RequirementBindingResult,
    t3: &SourceActionBindingReport,
    structured: &StructuredLeafCandidatesReport,
    requirements: &[u8],
) -> Result<VerifiedSaveSource, SourceError> {
    let parents = parents(bytes, t2, t3, structured).map_err(SourceError::ForeignParent)?;
    let requirement = requirement::derive(requirements, t2).map_err(SourceError::ForeignParent)?;
    let inventory = registration::derive(bytes).map_err(SourceError::PopulationMismatch)?;
    let file_registrations = registration::file_commands(&inventory)
        .map_err(SourceError::PopulationMismatch)?
        .to_vec();
    let (raw_zero_reference_routes, raw_zero_reference_set_sha256) =
        population::raw_routes(bytes, &file_registrations, t3)?;
    let population = FileCommandPopulationV1 {
        requirement,
        file_registrations,
        raw_zero_reference_routes,
        raw_zero_reference_set_sha256,
    };
    let selection = selection::derive(bytes, inventory).map_err(SourceError::InvalidSource)?;
    draft(bytes, parents, population, selection).map(VerifiedSaveSource)
}

pub(super) fn parents(
    bytes: &VerifiedSourceBytes,
    t2: &RequirementBindingResult,
    t3: &SourceActionBindingReport,
    structured: &StructuredLeafCandidatesReport,
) -> Result<SourceParents, String> {
    verify_parents(t2, t3, structured)?;
    Ok(SourceParents {
        fixed_revision: pins::REVISION,
        raw_t2_fingerprint: t2.fingerprint.clone(),
        raw_t3_fingerprint: t3.fingerprint.clone(),
        structured_fingerprint: structured.fingerprint.clone(),
        structured_identity_set_sha256: population::verify_structured(t3, structured)?,
        fixed_files: bytes
            .files
            .iter()
            .map(|(&path, text)| (path, sha256_hex(text.as_bytes())))
            .collect(),
    })
}

fn verify_parents(
    t2: &RequirementBindingResult,
    t3: &SourceActionBindingReport,
    structured: &StructuredLeafCandidatesReport,
) -> Result<(), String> {
    RequirementBindingResult::ensure_same_root(&t2.root, &t3.root)?;
    RequirementBindingResult::ensure_same_root(&t2.root, &structured.root)?;
    t2.validate_fingerprint()?;
    t3.validate_fingerprint()?;
    t3.validate_branch_span_precision()?;
    if t2.root.katana_revision != pins::REVISION
        || t2.fingerprint != t3.requirement_binding_fingerprint
        || t2.fingerprint != structured.requirement_binding_fingerprint
        || t3.fingerprint != structured.source_action_binding_fingerprint
        || structured.fingerprint != structured.fingerprint_value()?
    {
        return Err("fixed full T2, T3 and structured parents do not agree".into());
    }
    Ok(())
}

fn draft(
    bytes: &VerifiedSourceBytes,
    parents: SourceParents,
    population: FileCommandPopulationV1,
    selection: SelectionProgramProof,
) -> Result<SourceSaveDraftV1, SourceError> {
    let (registration, raw_t3_route) = save_origins(&population)?;
    let route = save_route::derive(bytes, registration).map_err(SourceError::InvalidSource)?;
    let (registration_identity, source_route_identity) =
        identity::source_route(registration, &population.requirement, &selection, &route)
            .map_err(SourceError::InvalidSource)?;
    Ok(SourceSaveDraftV1 {
        schema: DraftSchema::V1,
        use_only: DraftUse::DiagnosticOnly,
        execution: Execution::NotExecuted,
        profile_authentication: ProfileAuthentication::NotAuthenticated,
        canonical_candidate: CanonicalUse::Ineligible,
        parents,
        population,
        registration_identity,
        source_route_identity,
        raw_t3_route,
        selection,
        route,
    })
}

fn save_origins(
    population: &FileCommandPopulationV1,
) -> Result<(&OrderedRegistration, RawT3RouteRef), SourceError> {
    let id = registration::SAVE_ID;
    let registration = population
        .file_registrations
        .iter()
        .find(|item| item.id == id)
        .ok_or_else(|| SourceError::PopulationMismatch("missing file.save registration".into()))?;
    let route = population
        .raw_zero_reference_routes
        .iter()
        .find(|route| route.registration_id == id)
        .cloned()
        .ok_or_else(|| SourceError::PopulationMismatch("missing raw T3 file.save join".into()))?;
    Ok((registration, route))
}

pub(super) fn digest(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_vec(value)
        .map(|data| sha256_hex(&data))
        .map_err(|error| error.to_string())
}
