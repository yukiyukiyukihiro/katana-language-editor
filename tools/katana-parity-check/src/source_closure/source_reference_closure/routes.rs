use super::{InvalidEvidence, SourceParents, hash, model::RouteProof};
use crate::source_closure::{
    requirement_binding::RequirementBinding, requirement_diagnostic::drag_route_id,
    source_action_binding::SourceActionBindingReport,
    structured_leaf_candidates::StructuredLeafCandidate,
};

pub(super) fn derive(
    parents: &SourceParents<'_>,
    links: &[String],
) -> Result<Vec<RouteProof>, InvalidEvidence> {
    let mut routes = links
        .iter()
        .map(|link| proof(parents, link))
        .collect::<Result<Vec<_>, _>>()?;
    let ids = routes
        .iter()
        .map(|proof| &proof.route_id)
        .collect::<std::collections::BTreeSet<_>>();
    if ids.len() != routes.len() {
        return Err(InvalidEvidence::Pin(
            "duplicate source route identity".into(),
        ));
    }
    routes.sort_by(|a, b| a.route_id.cmp(&b.route_id));
    Ok(routes)
}

fn proof(parents: &SourceParents<'_>, link: &str) -> Result<RouteProof, InvalidEvidence> {
    let matches = parents
        .structured
        .candidates
        .iter()
        .filter(|candidate| candidate.identity_fingerprint == link)
        .collect::<Vec<_>>();
    let [candidate] = matches.as_slice() else {
        return Err(InvalidEvidence::Pin(
            "route candidate is missing or ambiguous".into(),
        ));
    };
    verify_branch(parents, &candidate.requirement_binding)?;
    verify_action(parents, candidate)?;
    let binding = &candidate.requirement_binding;
    Ok(RouteProof {
        route_id: drag_route_id(binding.span_start_line, binding.span_end_line)?,
        branch_id: binding.branch_id.clone(),
        candidate_fingerprint: link.into(),
        route: candidate.route.clone(),
    })
}

fn verify_branch(
    parents: &SourceParents<'_>,
    binding: &RequirementBinding,
) -> Result<(), InvalidEvidence> {
    let branches = parents
        .branches
        .branches
        .iter()
        .filter(|branch| {
            branch.branch_id == binding.branch_id
                && branch.file == binding.source_path
                && branch.span.start_line == binding.span_start_line
                && branch.span.end_line == binding.span_end_line
                && branch.source_excerpt_sha256 == binding.source_excerpt_sha256
        })
        .count();
    if branches != 1 {
        return Err(InvalidEvidence::Pin(
            "route differs from full branch parent".into(),
        ));
    }
    Ok(())
}

fn verify_action(
    parents: &SourceParents<'_>,
    candidate: &StructuredLeafCandidate,
) -> Result<(), InvalidEvidence> {
    let binding = &candidate.requirement_binding;
    let t2 = parents
        .t2
        .bindings
        .iter()
        .filter(|row| *row == binding)
        .count();
    let t3 = t3_match_count(parents, candidate)?;
    if t2 != 1
        || t3 != 1
        || !candidate
            .route
            .requirement_binding_ids
            .contains(&SourceActionBindingReport::binding_id(binding))
    {
        return Err(InvalidEvidence::Pin(
            "route differs from full T2/T3 parents".into(),
        ));
    }
    Ok(())
}

fn t3_match_count(
    parents: &SourceParents<'_>,
    candidate: &StructuredLeafCandidate,
) -> Result<usize, InvalidEvidence> {
    let route_sha = hash(&candidate.route)?;
    let t3 = parents
        .t3
        .candidates
        .iter()
        .map(hash)
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .filter(|sha| **sha == route_sha)
        .count();
    Ok(t3)
}
