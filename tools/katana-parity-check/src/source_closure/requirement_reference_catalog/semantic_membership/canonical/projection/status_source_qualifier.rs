use super::super::MembershipState;
use super::{
    CheckerRoleContract, Occurrence, RequirementRow, Role, Target, TypedFacts, source_qualifier,
};
use crate::source_closure::requirement_reference_catalog::model::{
    ReferenceForm, ReferenceKind, SelectionOutcome, SemanticUnresolved,
};

const STATUS_FILE: &str = "crates/katana-ui/src/views/top_bar/status_bar.rs";
const DIRTY_CELL: &str = " `top_bar/status_bar.rs`, `state` dirty source reached by closure ";

const ACTIVITY_CELL: &str = " `top_bar/status_bar.rs`, source-spanned activity producer closure ";

fn has_reviewed_source(row: &RequirementRow, typed: &TypedFacts) -> bool {
    match (row.requirement_id.as_str(), row.source_cell.as_str()) {
        ("status.dirty-indicator", DIRTY_CELL) => !typed.dirty_status_source.is_empty(),
        ("status.activity", ACTIVITY_CELL) => !typed.activity_status_source.is_empty(),
        _ => false,
    }
}

pub(super) fn outcome(
    row: &RequirementRow,
    occurrence: &Occurrence,
    typed: &TypedFacts,
    contract: &CheckerRoleContract,
) -> Result<Option<MembershipState>, String> {
    if !has_reviewed_source(row, typed)
        || occurrence.ordinal == 0
        || row.occurrences.get(occurrence.ordinal) != Some(occurrence)
        || !(source_qualifier::bare_unsupported(occurrence) || state_alias(occurrence))
    {
        return Ok(None);
    }
    let Some(reference) = row.occurrences.first() else {
        return Ok(None);
    };
    let selected = source_qualifier::has_reviewed_target(
        row,
        reference,
        contract,
        |target| matches!(target, Target::File { role: Role::File, identity } if identity.path == STATUS_FILE),
    )?;
    Ok(selected.then_some(if occurrence.raw == "," {
        MembershipState::ReferenceSeparator
    } else {
        MembershipState::ReferenceQualifier
    }))
}

fn state_alias(occurrence: &Occurrence) -> bool {
    occurrence.raw == "`state`"
        && occurrence.content == "state"
        && occurrence.form == ReferenceForm::CodeSpan
        && occurrence.kind == ReferenceKind::Unknown
        && occurrence.selection == SelectionOutcome::Unsupported
        && occurrence.file.is_none()
        && occurrence.files.is_empty()
        && occurrence.candidates.is_empty()
        && occurrence.unresolved.as_slice() == [SemanticUnresolved::UnsupportedSyntax]
}
