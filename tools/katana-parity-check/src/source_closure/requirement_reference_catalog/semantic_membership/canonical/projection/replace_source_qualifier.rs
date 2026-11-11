use super::super::MembershipState;
use super::source_qualifier;
use super::{CheckerRoleContract, Occurrence, RequirementRow, Role, Target, TypedFacts};
use crate::source_closure::{
    requirement_reference_catalog::model::{
        ReferenceForm, ReferenceKind, SelectionOutcome, SemanticUnresolved,
    },
    user_mandated_replace_route::{
        ACTION_DISPATCH, ACTION_TYPES, DOCUMENT_EDIT, REVIEWED_TREE_SHA256,
    },
};

const SOURCE_CELL: &str = concat!(
    " no fixed-revision KatanA editor-side control; ",
    "`crates/katana-ui/src/app_action_types.rs:AppAction::ReplaceText`, ",
    "`crates/katana-ui/src/app/action/dispatch.rs`, ",
    "`crates/katana-ui/src/app/document_edit.rs:DocumentEditOps::handle_replace_text` ",
    "define only the existing `ReplaceText` host route ",
);

pub(super) fn outcome(
    row: &RequirementRow,
    occurrence: &Occurrence,
    typed: &TypedFacts,
    contract: &CheckerRoleContract,
) -> Result<Option<MembershipState>, String> {
    if typed.replace_route_source_tree_sha256.as_deref() != Some(REVIEWED_TREE_SHA256)
        || !matches!(
            row.requirement_id.as_str(),
            "replace.current" | "replace.all"
        )
        || row.source_cell != SOURCE_CELL
        || !matches!(occurrence.ordinal, 0..=5 | 11..=17)
        || row.occurrences.get(occurrence.ordinal) != Some(occurrence)
        || !(source_qualifier::bare_unsupported(occurrence) || replace_name(occurrence))
    {
        return Ok(None);
    }
    Ok(reviewed_route(row, contract)?.then_some({
        if occurrence.raw == ";" {
            MembershipState::ReferenceSeparator
        } else {
            MembershipState::ReferenceQualifier
        }
    }))
}

const DECLARATION_ORDINAL: usize = 6;
const DISPATCH_ORDINAL: usize = 8;
const HANDLER_ORDINAL: usize = 10;

fn reviewed_route(row: &RequirementRow, contract: &CheckerRoleContract) -> Result<bool, String> {
    for (ordinal, role, path) in [
        (DECLARATION_ORDINAL, Role::EnumVariant, ACTION_TYPES),
        (DISPATCH_ORDINAL, Role::File, ACTION_DISPATCH),
        (HANDLER_ORDINAL, Role::Signature, DOCUMENT_EDIT),
        (HANDLER_ORDINAL, Role::Implementation, DOCUMENT_EDIT),
    ] {
        let Some(reference) = row.occurrences.get(ordinal) else {
            return Ok(false);
        };
        if !source_qualifier::has_reviewed_target(row, reference, contract, |target| {
            matches_route_target(target, role, path)
        })? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn matches_route_target(target: &Target, role: Role, path: &str) -> bool {
    match target {
        Target::File {
            role: found,
            identity,
        } => *found == role && identity.path == path,
        Target::Local {
            role: found,
            identity,
            ..
        } => *found == role && identity.path == path,
        _ => false,
    }
}

fn replace_name(occurrence: &Occurrence) -> bool {
    occurrence.raw == "`ReplaceText`"
        && occurrence.content == "ReplaceText"
        && occurrence.form == ReferenceForm::CodeSpan
        && occurrence.kind == ReferenceKind::Unknown
        && occurrence.selection == SelectionOutcome::Unsupported
        && occurrence.file.is_none()
        && occurrence.files.is_empty()
        && occurrence.candidates.is_empty()
        && occurrence.unresolved.as_slice() == [SemanticUnresolved::UnsupportedSyntax]
}
