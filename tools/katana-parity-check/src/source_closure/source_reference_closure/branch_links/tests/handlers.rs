use super::super::{Qualification, dispatch::CommandSite, handlers::HandlerScope};
use super::fixture::{self, Case};
use crate::source_closure::{artifact_model::BranchRecord, edge_model::ClosureEdge};
use std::collections::{BTreeMap, BTreeSet};

const HANDLER_COUNT: usize = 134;

pub(super) fn check(case: &Case<'_>) -> Result<(), String> {
    let links = &case.reference.branch_links;
    let subject = links.rows[fixture::execution(case)?]
        .occurrence_identity
        .as_ref()
        .ok_or("missing subject")?;
    let mut claims = links.bound_handlers.clone();
    for row in &links.rows {
        if let Qualification::ExecutionRequired { outcome, .. } = &row.qualification
            && outcome.starts_with("handler.")
        {
            let claim = CommandSite {
                occurrence: row
                    .occurrence_identity
                    .clone()
                    .ok_or("missing raw occurrence")?,
                qualification: row.qualification.clone(),
            };
            assert!(claims.insert(row.branch_id.clone(), claim).is_none());
        }
    }
    assert_eq!(claims.len(), HANDLER_COUNT);
    let bound = links.bound_handlers.len();
    eprintln!(
        "handler obligations: bound={bound} raw={}",
        claims.len() - bound
    );
    require_records(case, subject, claims)
}

fn require_records(
    case: &Case<'_>,
    subject: &str,
    mut claims: BTreeMap<String, CommandSite>,
) -> Result<(), String> {
    let mut records = records(case, &claims)?;
    reject_omissions(case, subject, &records)?;
    let mut proofs = BTreeSet::new();
    let mut outcomes = BTreeSet::new();
    let mut overlap = BTreeMap::new();
    for site in case.reference.branch_links.checked.handler_sites()? {
        let (branch, edge) = records.remove(&site.key()).ok_or("missing typed handler")?;
        let claim = claims.remove(&branch.branch_id).ok_or("missing claim")?;
        assert_eq!(claim.occurrence, subject);
        let (proof, outcome) = site.bind(branch, edge)?;
        assert!(proofs.insert(proof.clone()));
        assert!(outcomes.insert(outcome.clone()));
        assert_eq!(
            claim.qualification,
            Qualification::ExecutionRequired { proof, outcome }
        );
        if matches!(edge.kind.as_str(), "if" | "logical_and") {
            overlap
                .entry(edge.span.as_str())
                .or_insert_with(Vec::new)
                .push((branch, edge));
        }
        let mut changed = branch.clone();
        changed.condition.push(' ');
        assert!(site.bind(&changed, edge).is_err());
        let mut shifted = edge.clone();
        shifted.span.push('0');
        assert!(site.bind(branch, &shifted).is_err());
    }
    assert!(claims.is_empty() && records.is_empty());
    reject_swaps(case, overlap)
}

type Record<'a> = (&'a BranchRecord, &'a ClosureEdge);

type Records<'a> = BTreeMap<(&'a str, &'a str), Record<'a>>;

fn records<'a>(
    case: &'a Case<'_>,
    claims: &BTreeMap<String, CommandSite>,
) -> Result<Records<'a>, String> {
    let fixture = case.fixture;
    let view = fixture.binding.branch_scopes.validated_view(
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )?;
    let mut result = BTreeMap::new();
    for (id, edge) in view
        .branch_sites()
        .filter(|(id, _)| claims.contains_key(*id))
    {
        let branch = fixture
            .branches
            .branches
            .iter()
            .find(|b| b.branch_id == id)
            .ok_or("missing branch")?;
        let bound = fixture
            .binding
            .t2
            .bindings
            .iter()
            .any(|row| row.branch_id == id);
        assert_eq!(
            case.reference.branch_links.bound_handlers.contains_key(id),
            bound
        );
        assert!(
            result
                .insert((edge.span.as_str(), edge.kind.as_str()), (branch, edge))
                .is_none()
        );
    }
    Ok(result)
}

fn reject_omissions(case: &Case<'_>, subject: &str, records: &Records<'_>) -> Result<(), String> {
    let links = &case.reference.branch_links;
    let branches: BTreeMap<_, _> = records
        .values()
        .map(|&(branch, _)| (branch.branch_id.as_str(), branch))
        .collect();
    let mut edges = edge_index(records);
    let mut rejected = 0;
    for (&(span, kind), &(branch, edge)) in records {
        let sibling = match kind {
            "if" => "logical_and",
            "logical_and" => "if",
            _ => continue,
        };
        if !records.contains_key(&(span, sibling)) {
            continue;
        }
        let id = branch.branch_id.as_str();
        assert!(edges.remove(id).is_some());
        let partial = HandlerScope::capture(&links.checked, &branches, &edges)?;
        let result = partial.project(
            &links.checked,
            &case.fixture.binding.t2,
            subject,
            &mut links.rows.clone(),
        );
        let expected = format!("missing handler branch {kind}: {span}");
        assert_eq!(result.err().as_deref(), Some(expected.as_str()));
        edges.insert(id, edge);
        rejected += 1;
    }
    assert_eq!(rejected, 6);
    Ok(())
}

fn edge_index<'a>(records: &Records<'a>) -> BTreeMap<&'a str, &'a ClosureEdge> {
    records
        .values()
        .map(|&(branch, edge)| (branch.branch_id.as_str(), edge))
        .collect()
}

fn reject_swaps(case: &Case<'_>, overlap: BTreeMap<&str, Vec<Record<'_>>>) -> Result<(), String> {
    let links = &case.reference.branch_links;
    let mut collisions = BTreeSet::new();
    for site in links.checked.handler_sites()? {
        let (span, kind) = site.key();
        let Some(pair) = overlap.get(span).filter(|p| p.len() == 2) else {
            continue;
        };
        let (other, edge) = pair
            .iter()
            .find(|(_, edge)| edge.kind != kind)
            .ok_or("not distinct")?;
        assert!(site.bind(other, edge).is_err());
        collisions.insert((other.span.start_line, kind));
    }
    let expected = [45, 157, 189]
        .into_iter()
        .flat_map(|line| [(line, "if"), (line, "logical_and")]);
    assert_eq!(collisions, expected.collect());
    Ok(())
}
