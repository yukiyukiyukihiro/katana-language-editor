use super::{Occurrence, RequirementRow, SearchRouteFact, identity};
use crate::source_closure::requirement_reference_catalog::semantic_membership::{
    canonical::{projection::Target, role_contract::RoleEntry},
    model::Role,
};

const NO_LOCAL_CANDIDATES: &str =
    "sha256:e96eb768dd8fcdbbf3e0d98db7a11ee469161034a4cf2954d3f9f7830a1564ab";
const REVIEWED: &[(&str, &str)] = &[
    (
        "workspace-search.filename-result-select",
        "sha256:63fcd89162b7b7a3ceed975b2e28d5bebffd05b0ebe92e805d638fb5c6e31b0d",
    ),
    (
        "workspace-search.markdown-result-jump",
        "sha256:3f31df94482634d99f4211458f60bb103e585c725b45ecdee68bca51ea2d6301",
    ),
];

pub(in crate::source_closure::requirement_reference_catalog::semantic_membership::canonical) fn reviewed_entries(
    facts: &[SearchRouteFact],
) -> Result<Vec<RoleEntry>, String> {
    facts.iter().map(reviewed_entry).collect()
}

fn reviewed_entry(fact: &SearchRouteFact) -> Result<RoleEntry, String> {
    let expected = REVIEWED
        .iter()
        .find_map(|(requirement, digest)| (*requirement == fact.requirement_id).then_some(*digest))
        .ok_or_else(|| format!("search action route is unreviewed: {}", fact.requirement_id))?;
    if route_digest(fact)? != expected {
        return Err(format!(
            "reviewed search action route differs: {}",
            fact.requirement_id
        ));
    }
    Ok(RoleEntry {
        row_identity: fact.row_identity.clone(),
        requirement_id: fact.requirement_id.clone(),
        occurrence_identity: fact.occurrence_identity.clone(),
        ordinal: fact.ordinal,
        ordered_candidate_set_sha256: NO_LOCAL_CANDIDATES.into(),
        expected_candidates: Vec::new(),
        targets: vec![
            Target::LineRange {
                role: Role::SourceLineRange,
                identity: fact.range.clone(),
            },
            Target::SearchActionRoute {
                role: Role::SearchActionRoute,
                identity: Box::new(fact.clone()),
                identity_sha256: expected.into(),
            },
        ],
    })
}

pub(in crate::source_closure::requirement_reference_catalog::semantic_membership::canonical) fn validate_target(
    role: Role,
    fact: &SearchRouteFact,
    digest: &str,
    row: &RequirementRow,
    occurrence: &Occurrence,
    facts: &[SearchRouteFact],
) -> Result<(), String> {
    if role != Role::SearchActionRoute
        || fact.requirement_id != row.requirement_id
        || fact.row_identity != identity::digest("kle.stage-b.row-full-identity.v1", row)?
        || fact.occurrence_identity
            != identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?
        || fact.ordinal != occurrence.ordinal
        || occurrence.line_range.as_ref() != Some(&fact.range)
        || route_digest(fact)? != digest
    {
        return Err("search route target differs from authenticated occurrence".into());
    }
    let matching = facts
        .iter()
        .map(route_digest)
        .collect::<Result<Vec<_>, _>>()?;
    if !matching.iter().any(|candidate| candidate == digest) {
        return Err("search route target has no matching authenticated fact".into());
    }
    Ok(())
}

fn route_digest(fact: &SearchRouteFact) -> Result<String, String> {
    identity::digest("kle.stage-b.search-action-route.v1", fact)
}
