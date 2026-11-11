use super::{
    super::MembershipState, CheckerRoleContract, Occurrence, RequirementRow, SelectionOutcome,
    Target, dependency_qualifier, search_data_qualifier, tab_source_qualifier,
};
use crate::source_closure::requirement_reference_catalog::model::{
    ReferenceForm, ReferenceKind, SemanticUnresolved,
};

pub(super) fn membership_outcome(
    row: &RequirementRow,
    occurrence: &Occurrence,
    bound: bool,
    targets: &[Target],
    contract: &CheckerRoleContract,
) -> Result<(MembershipState, Vec<String>), String> {
    if !bound
        && (dependency_qualifier::is_reviewed(row, occurrence, contract)?
            || search_data_qualifier::is_reviewed(row, occurrence, contract)?
            || tab_source_qualifier::is_reviewed(row, occurrence, contract)?)
    {
        return Ok((MembershipState::ReferenceQualifier, Vec::new()));
    }
    Ok(outcome(row, occurrence, bound, targets))
}

fn between_references(row: &RequirementRow, item: &Occurrence) -> bool {
    if !is_bare_separator(item) {
        return false;
    }
    let Some(start) = item.ordinal.checked_sub(1) else {
        return false;
    };
    let Some([before, separator, after, ..]) = row.occurrences.get(start..) else {
        return false;
    };
    if separator != item
        || !is_authenticated_reference(before)
        || !is_authenticated_reference(after)
    {
        return false;
    }
    let cell = &row.source_cell;
    raw_matches(cell, before)
        && raw_matches(cell, separator)
        && raw_matches(cell, after)
        && whitespace(cell, before.cell_span.end, item.cell_span.start)
        && whitespace(cell, item.cell_span.end, after.cell_span.start)
}

fn is_bare_separator(item: &Occurrence) -> bool {
    item.form == ReferenceForm::Bare
        && item.kind == ReferenceKind::Unknown
        && item.selection == SelectionOutcome::Unsupported
        && matches!(item.raw.as_str(), "," | ";")
        && item.content == item.raw
        && item.cell_span == item.content_span
        && item.delimiter_width.is_none()
        && item.file.is_none()
        && item.files.is_empty()
        && item.candidates.is_empty()
        && item.unresolved.as_slice() == [SemanticUnresolved::UnsupportedSyntax]
}

fn is_authenticated_reference(item: &Occurrence) -> bool {
    matches!(
        item.selection,
        SelectionOutcome::FileOnly
            | SelectionOutcome::FileLineRange
            | SelectionOutcome::FileSet
            | SelectionOutcome::UniqueSyntacticCandidate
            | SelectionOutcome::MultipleCandidates
    ) && item.authenticated_files().next().is_some()
}

fn raw_matches(cell: &str, item: &Occurrence) -> bool {
    cell.get(item.cell_span.start..item.cell_span.end) == Some(item.raw.as_str())
}

fn whitespace(cell: &str, start: usize, end: usize) -> bool {
    cell.get(start..end)
        .is_some_and(|gap| gap.bytes().all(|byte| matches!(byte, b' ' | b'\t')))
}

pub(super) fn outcome(
    row: &RequirementRow,
    occurrence: &Occurrence,
    bound: bool,
    targets: &[Target],
) -> (MembershipState, Vec<String>) {
    if !bound && between_references(row, occurrence) {
        (MembershipState::ReferenceSeparator, Vec::new())
    } else {
        (
            membership_state(bound, targets),
            open_obligations(occurrence, bound, targets),
        )
    }
}

fn open_obligations(o: &Occurrence, bound: bool, targets: &[Target]) -> Vec<String> {
    let mut open = vec![
        "reviewed_selection_absent".into(),
        "behavior_and_execution_not_proven".into(),
    ];
    if bound {
        open.retain(|reason| reason != "reviewed_selection_absent");
    }
    if targets.is_empty() {
        open.push("unsupported_missing_or_ambiguous_reference".into());
    }
    if !o.unresolved.is_empty() {
        open.push("v1_unresolved_retained".into());
    }
    open
}

fn membership_state(bound: bool, targets: &[Target]) -> MembershipState {
    if bound {
        MembershipState::RoleContractBound
    } else if targets.is_empty() {
        MembershipState::Open
    } else {
        MembershipState::SourceOnly
    }
}

#[cfg(test)]
#[path = "separator_tests.rs"]
mod tests;
