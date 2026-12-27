#![cfg(test)]

use super::super::source::BranchInput;
use super::{
    dialog,
    fixture::{self, Case},
};
use std::collections::BTreeSet;

pub(super) fn is_temporary(input: &BranchInput) -> bool {
    input.branch.symbol == "impl::open_as_temporary_workspace"
}

pub(super) fn check(case: &Case<'_>) -> Result<(), String> {
    let links = &case.reference.branch_links;
    let subject = &links.rows[fixture::execution(case)?].occurrence_identity;
    let mut proofs = BTreeSet::new();
    let mut actual = BTreeSet::new();
    for (input, row) in links.inputs.iter().zip(&links.rows) {
        if !is_temporary(input) {
            continue;
        }
        let (proof, outcome) = dialog::require_execution(row, subject)?;
        assert!(proofs.insert(proof));
        let branch = &input.branch;
        assert!(actual.insert((
            branch.span.start_line,
            branch.kind.as_str(),
            outcome.clone()
        )));
    }
    assert_eq!(actual, expected());
    Ok(())
}

fn expected() -> BTreeSet<(usize, &'static str, String)> {
    let mut sites = BTreeSet::new();
    for (line, kind, outcome) in [
        (57, "if", "invalid_file"),
        (57, "if_then", "invalid_file"),
        (59, "return", "invalid_file"),
        (61, "let_else", "missing_parent"),
        (61, "let_else_body", "missing_parent"),
        (63, "return", "missing_parent"),
    ] {
        sites.insert((
            line,
            kind,
            format!("file_temporary.{outcome}.requires_input_effect"),
        ));
    }
    sites
}

pub(super) fn reject_drift(
    rows: &mut Vec<BranchInput>,
    rejected: impl Fn(&[BranchInput]) -> bool,
) -> Result<(), String> {
    let returns = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| is_temporary(row) && row.branch.kind == "return")
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    let &[left, right] = returns.as_slice() else {
        return Err("temporary return population differs".into());
    };
    assert_eq!(rows[left].branch.condition, rows[right].branch.condition);
    swap_spans(rows, left, right);
    assert!(rejected(rows));
    swap_spans(rows, left, right);
    let item = rows.remove(right);
    assert!(rejected(rows));
    rows.insert(right, item);
    rows.push(dialog::copy_input(&rows[right]));
    assert!(rejected(rows));
    rows.pop().ok_or("temporary duplicate missing")?;
    assert!(!rejected(rows));
    Ok(())
}

fn swap_spans(rows: &mut [BranchInput], left: usize, right: usize) {
    let (before, after) = rows.split_at_mut(right);
    std::mem::swap(&mut before[left].edge.span, &mut after[0].edge.span);
}
