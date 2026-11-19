use std::collections::BTreeMap;

use serde::{
    Deserialize,
    de::{
        DeserializeOwned,
        value::{Error, MapDeserializer},
    },
};

use crate::source_closure::{
    artifact_model::{ActionOrigin, ActionOriginsArtifact},
    requirement_binding::RequirementBindingResult,
    source_action_binding::SourceActionRouteCandidate,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DefinitionSite {
    file: String,
    symbol: String,
    enum_span: String,
    variant_span: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConstructionSite {
    file: String,
    symbol: String,
    span: String,
    action: String,
    style: String,
}

pub(super) fn verify(
    report: &StructuredLeafCandidatesReport,
    origins: &ActionOriginsArtifact,
) -> Result<(), String> {
    RequirementBindingResult::ensure_same_root(&report.root, &origins.root)?;
    let mut index = BTreeMap::new();
    for origin in &origins.actions {
        if index.insert(origin.action_id.as_str(), origin).is_some() {
            return Err(format!("duplicate action origin: {}", origin.action_id));
        }
    }
    for candidate in &report.candidates {
        let route = &candidate.route;
        let action = format!("AppAction::{}", route.action_variant);
        let origin = index
            .get(action.as_str())
            .ok_or_else(|| format!("source selection action origin missing: {action}"))?;
        verify_route(route, origin)?;
    }
    Ok(())
}

fn verify_route(route: &SourceActionRouteCandidate, origin: &ActionOrigin) -> Result<(), String> {
    let action = format!("AppAction::{}", route.action_variant);
    if matches(route, origin)
        .map_err(|error| format!("source selection action origin differs: {action}: {error}"))?
    {
        Ok(())
    } else {
        Err(format!("source selection action origin differs: {action}"))
    }
}

fn matches(route: &SourceActionRouteCandidate, origin: &ActionOrigin) -> Result<bool, String> {
    let definition: DefinitionSite = parse(&origin.definition_span)?;
    let sites = origin
        .construction_sites
        .iter()
        .map(|site| parse::<ConstructionSite>(site))
        .collect::<Result<Vec<_>, _>>()?;
    let action = format!("AppAction::{}", route.action_variant);
    Ok(definition.file == route.definition.path
        && definition.variant_span == route.definition.span
        && !definition.symbol.is_empty()
        && !definition.enum_span.is_empty()
        && sites
            .iter()
            .filter(|site| {
                site.action == action
                    && site.file == route.construction.path
                    && site.span == route.construction.span
                    && !site.symbol.is_empty()
                    && !site.style.is_empty()
            })
            .count()
            == 1)
}

fn parse<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    let fields = text
        .split(';')
        .map(|field| {
            field
                .split_once('=')
                .filter(|(key, value)| !key.is_empty() && !value.is_empty())
                .ok_or("malformed action origin site field")
        })
        .collect::<Result<Vec<_>, _>>()?;
    T::deserialize(MapDeserializer::<_, Error>::new(fields.into_iter()))
        .map_err(|error| format!("invalid action origin site: {error}"))
}

#[cfg(test)]
#[path = "origin_tests.rs"]
mod tests;
