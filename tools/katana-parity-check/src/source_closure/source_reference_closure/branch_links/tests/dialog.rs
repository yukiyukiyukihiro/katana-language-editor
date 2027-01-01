#![cfg(test)]

use super::super::{Qualification, Relation, source::BranchInput};
use super::fixture::{self, Case};
use std::collections::BTreeSet;

#[test]
fn current_file_dialog_only_binds_guard_and_current_outcomes() -> Result<(), String> {
    fixture::with_positive(check)
}

fn check(case: &Case<'_>) -> Result<(), String> {
    let links = &case.reference.branch_links;
    super::temporary::check(case)?;
    reject_incomplete(case)?;
    let subject = &links.rows[fixture::execution(case)?].occurrence_identity;
    let mut found = BTreeSet::new();
    let mut proofs = BTreeSet::new();
    let mut others = BTreeSet::new();
    for (input, row) in links.inputs.iter().zip(&links.rows) {
        let branch = &input.branch;
        if !is_dialog(input) {
            continue;
        }
        let start = branch.span.start_line;
        let kind = branch.kind.as_str();
        /* WHY: 同じmatchの新規workspaceと空の既定処理には、現workspaceの証明を流用しない。 */
        if matches!(start, 175 | 181) {
            assert_eq!(row.qualification, Qualification::Open);
            assert!(row.occurrence_identity.is_none());
            assert!(others.insert((start, kind)));
            continue;
        }
        let (proof, outcome) = require_execution(row, subject)?;
        assert!(proofs.insert(proof));
        assert!(found.insert((start, kind, outcome.clone())));
    }
    assert_eq!(found, expected());
    require_excluded(others);
    Ok(())
}

fn require_excluded(others: BTreeSet<(usize, &str)>) {
    assert_eq!(
        others,
        BTreeSet::from([
            (175, "match"),
            (175, "match_body"),
            (181, "match"),
            (181, "match_body")
        ])
    );
}

fn is_dialog(input: &BranchInput) -> bool {
    matches!(
        input.branch.symbol.as_str(),
        "impl::handle_action_pick_open_file" | "impl::handle_pick_open_file_result"
    )
}

pub(super) fn require_execution<'a>(
    row: &'a Relation,
    subject: &Option<String>,
) -> Result<(&'a str, &'a String), String> {
    let Qualification::ExecutionRequired { proof, outcome } = &row.qualification else {
        return Err(format!("unqualified file dialog branch: {}", row.span));
    };
    assert_eq!(&row.occurrence_identity, subject);
    Ok((proof, outcome))
}

fn copied_route(rows: &[BranchInput]) -> Vec<BranchInput> {
    rows.iter()
        .filter(|row| is_dialog(row) || super::temporary::is_temporary(row))
        .map(copy_input)
        .collect()
}

pub(super) fn copy_input(row: &BranchInput) -> BranchInput {
    BranchInput {
        ordinal: row.ordinal,
        raw: row.raw.clone(),
        branch: row.branch.clone(),
        edge: row.edge.clone(),
    }
}

fn reject_incomplete(case: &Case<'_>) -> Result<(), String> {
    let links = &case.reference.branch_links;
    let subject = links.rows[fixture::execution(case)?]
        .occurrence_identity
        .as_deref()
        .ok_or("missing control occurrence")?;
    let mut dialog = copied_route(&links.inputs);
    let project = |rows: &[BranchInput]| links.projection.project(rows, &links.checked, subject);
    project(&dialog).map_err(|err| err.to_string())?;
    super::temporary::reject_drift(&mut dialog, |inputs| project(inputs).is_err())?;
    let i = dialog
        .iter()
        .position(|input| input.branch.span.start_line == 183 && input.branch.kind == "match_body")
        .ok_or("missing cancellation control")?;
    let mut item = dialog.remove(i);
    assert!(project(&dialog).is_err());
    dialog.push(copy_input(&item));
    dialog.push(copy_input(&item));
    assert!(project(&dialog).is_err());
    dialog.truncate(dialog.len() - 2);
    item.branch.condition.push(' ');
    dialog.push(item);
    assert!(project(&dialog).is_err());
    Ok(())
}

fn expected() -> BTreeSet<(usize, &'static str, String)> {
    let mut sites = BTreeSet::new();
    for (line, kind) in [(157, "if"), (157, "if_then"), (160, "return")] {
        sites.insert((
            line,
            kind,
            "file_dialog.headless.requires_input_effect".into(),
        ));
    }
    for (line, outcome) in [
        (174, "picked"),
        (178, "current_workspace"),
        (183, "cancelled"),
        (184, "unavailable"),
    ] {
        for kind in ["match", "match_body"] {
            sites.insert((
                line,
                kind,
                format!("file_dialog.{outcome}.requires_input_effect"),
            ));
        }
    }
    sites
}
