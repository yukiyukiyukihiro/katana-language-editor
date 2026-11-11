use super::{CheckerRoleContract, Occurrence, RequirementRow, Role, Target, source_qualifier};
use crate::source_closure::requirement_reference_catalog::model::{ReferenceForm, ReferenceKind};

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
