use super::super::Qualification;
use super::fixture::{self, Case};
use crate::source_closure::{artifact_model::BranchRecord, edge_model::ClosureEdge};
use std::collections::BTreeSet;

#[test]
fn six_dispatch_arms_bind_pattern_and_body_without_claiming_test_or_host_execution()
-> Result<(), String> {
    fixture::with_positive(check)
}

fn check(case: &Case<'_>) -> Result<(), String> {
    let checked = &case.reference.branch_links.checked;
    let records = dispatch_records(case)?;
    let mut observed = BTreeSet::new();
    let mut proofs = BTreeSet::new();
    for site in checked.dispatch_sites()? {
        let mut records = records
            .iter()
            .copied()
            .filter(|(_, edge)| edge.span == site.locator());
        let (branch, edge) = records.next().ok_or("verified dispatch edge missing")?;
        assert!(records.next().is_none());
        let id = branch.branch_id.as_str();
        let (proof, outcome) = site.bind(branch, edge)?;
        if branch.symbol == "impl::handle_pick_open_workspace_result" {
            let role = match branch.span.start_line {
                181 => "picked",
                182 => "cancelled",
                183 => "unavailable",
                _ => return Err("unexpected workspace dialog branch".into()),
            };
            assert_eq!(
                outcome,
                format!(
                    "file.open_workspace.{role}.{}.requires_input_effect",
                    edge.kind
                )
            );
        }
        assert!(proofs.insert(proof.clone()));
        assert!(observed.insert(outcome.clone()));
        require_membership(case, id, proof, outcome)?;
        let mut shifted = edge.clone();
        shifted.span.push('0');
        assert!(site.bind(branch, &shifted).is_err());
        let mut changed = branch.clone();
        changed.condition.push(' ');
        assert!(site.bind(&changed, edge).is_err());
    }
    super::handlers::check(case)?;
    check_other_document(case)?;
    reject_incomplete_or_foreign(case)?;
    assert_eq!(observed, expected_outcomes());
    Ok(())
}

fn dispatch_records<'a>(
    case: &'a Case<'_>,
) -> Result<Vec<(&'a BranchRecord, &'a ClosureEdge)>, String> {
    let fixture = case.fixture;
    let view = fixture.binding.branch_scopes.validated_view(
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )?;
    view.branch_sites()
        .filter(|(_, edge)| {
            matches!(edge.kind.as_str(), "match" | "match_body")
                && matches!(
                    edge.from_symbol.as_str(),
                    "impl::dispatch_action"
                        | "impl::dispatch_secondary"
                        | "impl::handle_pick_open_workspace_result"
                )
        })
        .map(|(id, edge)| {
            fixture
                .branches
                .branches
                .iter()
                .find(|row| row.branch_id == id)
                .map(|row| (row, edge))
                .ok_or_else(|| "verified dispatch branch missing".to_owned())
        })
        .collect()
}

fn require_membership(
    case: &Case<'_>,
    id: &str,
    proof: String,
    outcome: String,
) -> Result<(), String> {
    let links = &case.reference.branch_links;
    assert!(!links.rows.iter().any(|row| row.branch_id == id));
    assert!(
        case.fixture
            .binding
            .t2
            .bindings
            .iter()
            .any(|row| row.branch_id == id)
    );
    let row = links
        .command_sites
        .get(id)
        .ok_or("dispatch relation missing")?;
    let subject = &links.rows[super::fixture::execution(case)?].occurrence_identity;
    let subject = subject.as_ref().ok_or("FileCommands occurrence missing")?;
    assert_eq!(&row.occurrence, subject);
    assert_eq!(
        row.qualification,
        Qualification::ExecutionRequired { proof, outcome }
    );
    Ok(())
}

fn reject_incomplete_or_foreign(case: &Case<'_>) -> Result<(), String> {
    let links = &case.reference.branch_links;
    let subject = &links.rows[super::fixture::execution(case)?].occurrence_identity;
    let subject = subject.as_ref().ok_or("FileCommands occurrence missing")?;
    let verify = |rows: &super::super::dispatch::CommandSites| {
        links.dispatch.require(&links.checked, subject, rows)
    };
    verify(&links.command_sites)?;
    for id in links.command_sites.keys() {
        let mut rows = links.command_sites.clone();
        let mut row = rows.remove(id).ok_or("missing baseline dispatch row")?;
        assert!(verify(&rows).is_err());
        row.occurrence.push('0');
        rows.insert(id.clone(), row);
        assert!(verify(&rows).is_err());
    }
    Ok(())
}

fn check_other_document(case: &Case<'_>) -> Result<(), String> {
    let links = &case.reference.branch_links;
    let fixture = case.fixture;
    /* WHY: 引数付きCloseDocumentは同じ関数を呼ぶが、CloseActiveDocumentではない。 */
    let other = fixture
        .branches
        .branches
        .iter()
        .find(|row| {
            row.symbol == "impl::dispatch_action"
                && row.kind == "match"
                && row.condition == "AppAction::CloseDocument(idx)"
        })
        .ok_or("other document close arm missing")?;
    assert!(!links.command_sites.contains_key(&other.branch_id));
    assert!(
        fixture
            .binding
            .t2
            .bindings
            .iter()
            .any(|row| row.branch_id == other.branch_id)
    );
    Ok(())
}

fn expected_outcomes() -> BTreeSet<String> {
    let commands = [
        "open_workspace",
        "open_workspace.picked",
        "open_workspace.cancelled",
        "open_workspace.unavailable",
        "open_file_current_workspace",
        "close_workspace",
        "save",
        "close_document",
        "restore_closed",
    ];
    commands
        .iter()
        .flat_map(|command| {
            ["match", "match_body"]
                .map(|kind| format!("file.{command}.{kind}.requires_input_effect"))
        })
        .collect::<BTreeSet<_>>()
}
