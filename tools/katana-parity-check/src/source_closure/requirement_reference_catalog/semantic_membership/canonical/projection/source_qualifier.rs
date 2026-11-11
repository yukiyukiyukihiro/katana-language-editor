use super::{CheckerRoleContract, Occurrence, RequirementRow, Target, identity};
use crate::source_closure::requirement_reference_catalog::model::{
    ReferenceForm, ReferenceKind, SelectionOutcome, SemanticUnresolved,
};

pub(super) fn has_reviewed_target(
    row: &RequirementRow,
    reference: &Occurrence,
    contract: &CheckerRoleContract,
    accepts: impl Fn(&Target) -> bool,
) -> Result<bool, String> {
    let row_identity = identity::digest("kle.stage-b.row-full-identity.v1", row)?;
    let reference_identity =
        identity::digest("kle.stage-b.occurrence-full-identity.v1", reference)?;
    Ok(contract.entries.iter().any(|entry| {
        entry.requirement_id == row.requirement_id
            && entry.row_identity == row_identity
            && entry.ordinal == reference.ordinal
            && entry.occurrence_identity == reference_identity
            && entry.targets.iter().any(&accepts)
    }))
}

pub(super) fn bare_unsupported(item: &Occurrence) -> bool {
    item.raw == item.content
        && item.kind == ReferenceKind::Unknown
        && item.form == ReferenceForm::Bare
        && item.selection == SelectionOutcome::Unsupported
        && item.file.is_none()
        && item.files.is_empty()
        && item.candidates.is_empty()
        && item.unresolved.as_slice() == [SemanticUnresolved::UnsupportedSyntax]
}
