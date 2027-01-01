use super::{
    InvalidEvidence, Qualification, Relation, SourceParents, dispatch, handlers::HandlerScope, hash,
};
use crate::source_closure::{
    artifact_model::BranchRecord, edge_model::ClosureEdge, requirement_binding::UnboundBranch,
    static_command::ValidatedFamilyCd,
};
use std::collections::BTreeMap;
pub(super) mod byte_site;
mod guards;
mod projection;
pub(super) use projection::PreparedProjection;

pub(super) struct BranchInput {
    pub(super) ordinal: usize,
    pub(super) raw: UnboundBranch,
    pub(super) branch: BranchRecord,
    pub(super) edge: ClosureEdge,
}

pub(super) struct Scope {
    pub(super) inputs: Vec<BranchInput>,
    pub(super) dispatch: dispatch::DispatchScope,
    pub(super) handlers: HandlerScope,
}

pub(super) fn capture(
    p: &SourceParents<'_>,
    checked: &ValidatedFamilyCd,
) -> Result<Scope, InvalidEvidence> {
    p.scope_view
        .require_inputs(p.scopes, p.source, p.source_bytes, p.branches)?;
    let mut index = BTreeMap::new();
    for (id, edge) in p.scope_view.branch_sites() {
        if index.insert(id, edge).is_some() {
            return Err("duplicate branch relation scope site".to_owned().into());
        }
    }
    let branches = p
        .branches
        .branches
        .iter()
        .map(|branch| (branch.branch_id.as_str(), branch))
        .collect::<BTreeMap<_, _>>();
    let dispatch = dispatch::DispatchScope::capture(checked, p, &branches, &index)?;
    let inputs =
        p.t2.unbound_branches
            .iter()
            .enumerate()
            .map(|(ordinal, raw)| capture_one(ordinal, raw, &branches, &index))
            .collect::<Result<_, _>>()?;
    let handlers = HandlerScope::capture(checked, &branches, &index)?;
    Ok(Scope {
        inputs,
        dispatch,
        handlers,
    })
}

fn capture_one(
    ordinal: usize,
    raw: &UnboundBranch,
    branches: &BTreeMap<&str, &BranchRecord>,
    edges: &BTreeMap<&str, &ClosureEdge>,
) -> Result<BranchInput, InvalidEvidence> {
    let branch = branches
        .get(raw.branch_id.as_str())
        .ok_or_else(|| "branch relation raw ID absent".to_owned())?;
    let edge = edges
        .get(raw.branch_id.as_str())
        .ok_or_else(|| "branch relation exact scope absent".to_owned())?;
    require_record(raw, branch)?;
    Ok(BranchInput {
        ordinal,
        raw: raw.clone(),
        branch: (**branch).clone(),
        edge: (**edge).clone(),
    })
}

fn relation(
    input: &BranchInput,
    occurrence: &str,
    qualification: Qualification,
) -> Result<Relation, InvalidEvidence> {
    let occurrence_identity = matches!(&qualification, Qualification::ExecutionRequired { .. })
        .then(|| occurrence.to_owned());
    Ok(Relation {
        ordinal: input.ordinal,
        raw_identity: hash(&input.raw)?,
        branch_id: input.branch.branch_id.clone(),
        branch_identity: hash(&input.branch)?,
        edge_identity: hash(&input.edge)?,
        owner: input.branch.symbol.clone(),
        kind: input.branch.kind.clone(),
        span: input.edge.span.clone(),
        occurrence_identity,
        qualification,
    })
}

pub(super) fn require_raw(inputs: &[BranchInput], raw: &[UnboundBranch]) -> Result<(), String> {
    if inputs.len() != raw.len() {
        return Err("branch relation raw population differs".into());
    }
    for (ordinal, (input, actual)) in inputs.iter().zip(raw).enumerate() {
        if input.ordinal != ordinal || &input.raw != actual {
            return Err("branch relation ordered raw record differs".into());
        }
        require_record(actual, &input.branch)?;
    }
    Ok(())
}

fn require_record(raw: &UnboundBranch, branch: &BranchRecord) -> Result<(), String> {
    let same = raw.branch_id == branch.branch_id
        && raw.file == branch.file
        && raw.symbol == branch.symbol
        && raw.kind == branch.kind
        && raw.span_start_line == branch.span.start_line
        && raw.span_end_line == branch.span.end_line
        && raw.condition == branch.condition
        && raw.active_profile_ids == branch.active_profile_ids
        && raw.incoming_edges == branch.incoming_edges
        && raw.source_excerpt_sha256 == branch.source_excerpt_sha256
        && raw.inactive_profile_predicates.len() == branch.inactive_profile_predicates.len()
        && raw
            .inactive_profile_predicates
            .iter()
            .zip(&branch.inactive_profile_predicates)
            .all(|(left, right)| {
                left.profile_id == right.profile_id && left.predicate == right.predicate
            });
    if !same {
        return Err("branch relation full raw record differs from catalog".into());
    }
    Ok(())
}
