use std::collections::BTreeSet;

use super::{
    action_sites::ActionSites,
    model::{OrderedRegistration, RawT3RouteRef, SourceError},
    pins,
    registration::FILE_IDS,
    source::{VerifiedSourceBytes, digest},
};
use crate::source_closure::{
    source_action_binding::{SourceActionBindingReport, SourceActionRouteCandidate},
    structured_leaf_candidates::{StructuredLeafCandidatesReport, route_identity},
};

const STRUCTURED_IDENTITY_COUNT: usize = 182;
const SAVE_REGISTRATION_INDEX: usize = 3;

const ZERO_REFERENCE: [(usize, &str, bool); 4] = [
    (1, "PickOpenFileInCurrentWorkspace", false),
    (2, "CloseWorkspace", true),
    (SAVE_REGISTRATION_INDEX, "SaveDocument", true),
    (5, "RestoreClosedDocument", false),
];

pub(super) fn raw_routes(
    bytes: &VerifiedSourceBytes,
    file: &[OrderedRegistration],
    t3: &SourceActionBindingReport,
) -> Result<(Vec<RawT3RouteRef>, String), SourceError> {
    let raw = t3
        .candidates
        .iter()
        .filter(|route| {
            route.requirement_binding_ids.is_empty()
                && route.construction.path == pins::FILE_COMMANDS
        })
        .collect::<Vec<_>>();
    if raw.len() != ZERO_REFERENCE.len() || !file.iter().map(|cmd| cmd.id.as_str()).eq(FILE_IDS) {
        return Err(SourceError::PopulationMismatch(
            "expected 6 registrations and 4 source-joined zero-ref routes".into(),
        ));
    }
    let routes = join_all(bytes, file, t3, &raw)?;
    let hash = identity_set(&routes)?;
    Ok((routes, hash))
}

fn join_all(
    bytes: &VerifiedSourceBytes,
    file: &[OrderedRegistration],
    t3: &SourceActionBindingReport,
    raw: &[&SourceActionRouteCandidate],
) -> Result<Vec<RawT3RouteRef>, SourceError> {
    ZERO_REFERENCE
        .iter()
        .map(|&(index, variant, primary)| {
            let cmd = file
                .get(index)
                .ok_or_else(|| SourceError::PopulationMismatch("missing fixed command".into()))?;
            let sites = ActionSites::derive(bytes, cmd, variant, primary)
                .map_err(SourceError::InvalidSource)?;
            join(t3, raw, &cmd.id, variant, &sites)
        })
        .collect()
}

fn identity_set(routes: &[RawT3RouteRef]) -> Result<String, SourceError> {
    let identities = routes
        .iter()
        .map(|route| route.route_identity.as_str())
        .collect::<BTreeSet<_>>();
    if identities.len() != ZERO_REFERENCE.len() {
        return Err(SourceError::AmbiguousRoute(
            "duplicate joined T3 route".into(),
        ));
    }
    digest(&("kle.static-command-file-zero-reference-set.v1", identities))
        .map_err(SourceError::InvalidSource)
}

fn join(
    t3: &SourceActionBindingReport,
    raw: &[&SourceActionRouteCandidate],
    id: &str,
    variant: &str,
    sites: &ActionSites,
) -> Result<RawT3RouteRef, SourceError> {
    let mut matches = raw
        .iter()
        .copied()
        .filter(|route| route.action_variant == variant && sites.matches(route));
    let route = matches.next().ok_or_else(|| {
        SourceError::PopulationMismatch(format!("no exact raw T3 AST join for {id}"))
    })?;
    if matches.next().is_some() {
        return Err(SourceError::AmbiguousRoute(format!(
            "multiple raw routes for {id}"
        )));
    }
    Ok(RawT3RouteRef {
        registration_id: id.into(),
        parent_fingerprint: t3.fingerprint.clone(),
        route_identity: route_identity(route).map_err(SourceError::InvalidSource)?,
        route: route.clone(),
    })
}

pub(super) fn verify_structured(
    t3: &SourceActionBindingReport,
    structured: &StructuredLeafCandidatesReport,
) -> Result<String, String> {
    let zero = t3
        .candidates
        .iter()
        .filter(|route| route.requirement_binding_ids.is_empty());
    if route_set(zero)? != route_set(structured.zero_reference_routes.iter())? {
        return Err("structured zero-reference routes differ from full raw T3".into());
    }
    let identities = unique_set(
        structured
            .candidates
            .iter()
            .map(|candidate| Ok(candidate.identity_fingerprint.as_str())),
    )?;
    if identities.len() != STRUCTURED_IDENTITY_COUNT {
        return Err("expected 182 fixed structured branch identities".into());
    }
    digest(&("kle.static-command-structured-identity-set.v1", identities))
}

fn route_set<'a>(
    routes: impl Iterator<Item = &'a SourceActionRouteCandidate>,
) -> Result<BTreeSet<String>, String> {
    unique_set(routes.map(route_identity))
}

fn unique_set<T: Ord>(
    values: impl Iterator<Item = Result<T, String>>,
) -> Result<BTreeSet<T>, String> {
    let mut set = BTreeSet::new();
    for value in values {
        if !set.insert(value?) {
            return Err("duplicate source identity".into());
        }
    }
    Ok(set)
}
