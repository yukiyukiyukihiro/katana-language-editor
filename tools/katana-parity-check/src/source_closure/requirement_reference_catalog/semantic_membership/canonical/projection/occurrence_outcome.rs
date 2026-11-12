use super::{
    super::MembershipState, CheckerRoleContract, Occurrence, RequirementRow, Role,
    SelectionOutcome, Target, TypedFacts, dependency_qualifier, fixed_source_qualifier,
    replace_source_qualifier, search_data_qualifier, source_qualifier, tab_source_qualifier,
};
use crate::source_closure::requirement_reference_catalog::model::{
    ReferenceForm, ReferenceKind, SemanticUnresolved,
};

pub(super) fn reviewed_source_outcome(
    row: &RequirementRow,
    occurrence: &Occurrence,
    typed: &TypedFacts,
    contract: &CheckerRoleContract,
) -> Result<Option<MembershipState>, String> {
    if let Some(outcome) = replace_source_qualifier::outcome(row, occurrence, typed, contract)? {
        return Ok(Some(outcome));
    }
    if dependency_qualifier::reviewed_cursor_entry(row, occurrence, typed, contract)? {
        return Ok(Some(MembershipState::ReferenceQualifier));
    }
    fixed_source_qualifier::outcome(row, occurrence, typed, contract)
}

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
    if !bound && before_reviewed_dependency(row, occurrence, contract)? {
        return Ok((MembershipState::ReferenceSeparator, Vec::new()));
    }
    Ok(outcome(row, occurrence, bound, targets))
}

fn between_references(row: &RequirementRow, item: &Occurrence) -> bool {
    separator_neighbors(row, item).is_some_and(|(before, after)| {
        is_authenticated_reference(before) && is_authenticated_reference(after)
    })
}

fn before_reviewed_dependency(
    row: &RequirementRow,
    item: &Occurrence,
    contract: &CheckerRoleContract,
) -> Result<bool, String> {
    let Some((before, after)) = separator_neighbors(row, item) else {
        return Ok(false);
    };
    if item.raw != ","
        || after.raw != "locked"
        || !dependency_qualifier::is_reviewed(row, after, contract)?
    {
        return Ok(false);
    }
    source_qualifier::has_reviewed_target(row, before, contract, |target| {
        matches!(
            target,
            Target::File {
                role: Role::File,
                ..
            }
        )
    })
}

fn separator_neighbors<'a>(
    row: &'a RequirementRow,
    item: &Occurrence,
) -> Option<(&'a Occurrence, &'a Occurrence)> {
    if !is_bare_separator(item) {
        return None;
    }
    let start = item.ordinal.checked_sub(1)?;
    let [before, separator, after, ..] = row.occurrences.get(start..)? else {
        return None;
    };
    let cell = &row.source_cell;
    (separator == item
        && raw_matches(cell, before)
        && raw_matches(cell, separator)
        && raw_matches(cell, after)
        && whitespace(cell, before.cell_span.end, item.cell_span.start)
        && whitespace(cell, item.cell_span.end, after.cell_span.start))
    .then_some((before, after))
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
    /* WHY: ソースの役割が照合済みの場合、実行効果だけの未解決理由は実行証跡の取得段階へ引き継ぐ。 */
    let only_execution_is_open = bound
        && !targets.is_empty()
        && o.unresolved.as_slice() == [SemanticUnresolved::ExecutionEffect];
    if !o.unresolved.is_empty() && !only_execution_is_open {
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
