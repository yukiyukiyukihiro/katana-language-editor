use super::{
    CheckerRoleContract, Occurrence, RequirementRow, Role, Target, TypedFacts, source_qualifier,
};
use crate::source_closure::external_ui_dependency::CursorSourceSpan;
use crate::source_closure::requirement_reference_catalog::model::{
    ReferenceForm, ReferenceKind, SelectionOutcome, SemanticUnresolved,
};

const SEMANTIC_OFFSET: usize = 2;
const DEPENDENCY_OFFSET: usize = 3;

pub(super) fn is_reviewed(
    row: &RequirementRow,
    occurrence: &Occurrence,
    contract: &CheckerRoleContract,
) -> Result<bool, String> {
    let Some(reference) = described_reference(row, occurrence) else {
        return Ok(false);
    };
    source_qualifier::has_reviewed_target(row, reference, contract, is_registry_definition)
}

const CURSOR_CELL: &str = " locked `egui::TextEdit` transitive `cursor_range.on_event` closure ";

pub(super) fn reviewed_cursor_entry(
    row: &RequirementRow,
    occurrence: &Occurrence,
    typed: &TypedFacts,
    contract: &CheckerRoleContract,
) -> Result<bool, String> {
    if row.requirement_id != "text.cursor-navigation-family"
        || row.source_cell != CURSOR_CELL
        || typed.cursor_entry_source.is_empty()
        || row.occurrences.get(occurrence.ordinal) != Some(occurrence)
        || !(cursor_call_qualifier(occurrence) || cursor_call_alias(occurrence))
    {
        return Ok(false);
    }
    let Some(reference) = row.occurrences.get(1) else {
        return Ok(false);
    };
    if !source_qualifier::has_reviewed_target(row, reference, contract, is_cursor_definition)? {
        return Ok(false);
    }
    if occurrence.raw == "locked" {
        return Ok(true);
    }
    Ok(
        source_qualifier::has_reviewed_target(row, reference, contract, is_cursor_invocation)?
            && (!matches!(occurrence.raw.as_str(), "transitive" | "closure")
                || CursorSourceSpan::covers_transitive_call(&typed.cursor_entry_source)),
    )
}

fn cursor_call_qualifier(item: &Occurrence) -> bool {
    matches!(item.raw.as_str(), "locked" | "transitive" | "closure")
        && source_qualifier::bare_unsupported(item)
}

fn is_cursor_definition(target: &Target) -> bool {
    matches!(target, Target::Typed { identity, .. } if is_registry_definition(target)
        && identity.path == "egui/src/widgets/text_edit/builder.rs")
}

fn is_cursor_invocation(target: &Target) -> bool {
    matches!(
        target,
        Target::Typed { role: Role::ExternalInvocation, identity, .. }
            if identity.origin == "fixed_katana_workspace"
                && identity.path == "crates/katana-ui/src/views/panels/editor/text_edit.rs"
                && identity.anchor.name == "TextEdit::show"
    )
}

fn cursor_call_alias(item: &Occurrence) -> bool {
    item.raw == "`cursor_range.on_event`"
        && item.content == "cursor_range.on_event"
        && item.form == ReferenceForm::CodeSpan
        && item.kind == ReferenceKind::Unknown
        && item.selection == SelectionOutcome::Unsupported
        && item.file.is_none()
        && item.files.is_empty()
        && item.candidates.is_empty()
        && item.unresolved.as_slice() == [SemanticUnresolved::UnsupportedSyntax]
}

fn described_reference<'a>(
    row: &'a RequirementRow,
    occurrence: &Occurrence,
) -> Option<&'a Occurrence> {
    let offset = match occurrence.content.as_str() {
        "locked" => 0,
        "semantic" => SEMANTIC_OFFSET,
        "dependency" => DEPENDENCY_OFFSET,
        _ => return None,
    };
    let start = occurrence.ordinal.checked_sub(offset)?;
    let [locked, reference, semantic, dependency, ..] = row.occurrences.get(start..)? else {
        return None;
    };
    if row.occurrences.get(occurrence.ordinal)? != occurrence
        || !qualifier_clause(row, locked, reference, semantic, dependency)
    {
        return None;
    }
    Some(reference)
}

fn qualifier_clause(
    row: &RequirementRow,
    locked: &Occurrence,
    reference: &Occurrence,
    semantic: &Occurrence,
    dependency: &Occurrence,
) -> bool {
    let expected = match reference.raw.as_str() {
        "`egui::TextEdit`" => "locked `egui::TextEdit` semantic dependency",
        "`egui::Event::Paste`" => "locked `egui::Event::Paste` semantic dependency",
        _ => return false,
    };
    reference.kind == ReferenceKind::Symbol
        && reference.form == ReferenceForm::CodeSpan
        && [locked, semantic, dependency]
            .into_iter()
            .zip(["locked", "semantic", "dependency"])
            .all(|(item, word)| item.raw == word && source_qualifier::bare_unsupported(item))
        && row
            .source_cell
            .get(locked.cell_span.start..dependency.cell_span.end)
            == Some(expected)
}

fn is_registry_definition(target: &Target) -> bool {
    matches!(
        target,
        Target::Typed { role: Role::ExternalDefinition, identity, .. }
            if identity.origin == "fixed_katana_registry_dependency"
    )
}
