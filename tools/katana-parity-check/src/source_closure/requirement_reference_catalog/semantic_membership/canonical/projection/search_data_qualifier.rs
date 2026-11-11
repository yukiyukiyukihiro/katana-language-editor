use super::{CheckerRoleContract, Occurrence, RequirementRow, Role, Target, source_qualifier};

const REQUIREMENT: &str = "workspace-search.markdown-history-family";
const TYPE_REFERENCE: usize = 15;
const SEARCH_REFERENCE: usize = 2;
const CLAUSE_FIRST: usize = 13;
const CLAUSE_LAST: usize = 30;
const CLAUSE: &str = "; the `crates/katana-core/src/workspace/types.rs:Workspace` data type is a supplemental input to the search implementation, not an input route";

pub(super) fn is_reviewed(
    row: &RequirementRow,
    occurrence: &Occurrence,
    contract: &CheckerRoleContract,
) -> Result<bool, String> {
    if row.requirement_id != REQUIREMENT
        || !(CLAUSE_FIRST..=CLAUSE_LAST).contains(&occurrence.ordinal)
        || occurrence.ordinal == TYPE_REFERENCE
        || !source_qualifier::bare_unsupported(occurrence)
        || !matches_clause(row, occurrence)
    {
        return Ok(false);
    }
    let Some(workspace) = row.occurrences.get(TYPE_REFERENCE) else {
        return Ok(false);
    };
    let Some(search) = row.occurrences.get(SEARCH_REFERENCE) else {
        return Ok(false);
    };
    Ok(
        source_qualifier::has_reviewed_target(row, workspace, contract, workspace_type)?
            && source_qualifier::has_reviewed_target(
                row,
                search,
                contract,
                search_accepts_workspace,
            )?,
    )
}

fn matches_clause(row: &RequirementRow, occurrence: &Occurrence) -> bool {
    let Some(first) = row.occurrences.get(CLAUSE_FIRST) else {
        return false;
    };
    let Some(last) = row.occurrences.get(CLAUSE_LAST) else {
        return false;
    };
    row.occurrences.get(occurrence.ordinal) == Some(occurrence)
        && row
            .source_cell
            .get(first.cell_span.start..last.cell_span.end)
            == Some(CLAUSE)
        && row
            .source_cell
            .get(occurrence.cell_span.start..occurrence.cell_span.end)
            == Some(occurrence.raw.as_str())
}

fn workspace_type(target: &Target) -> bool {
    matches!(
        target,
        Target::Local { role: Role::StructDeclaration, identity, .. }
            if identity.path == "crates/katana-core/src/workspace/types.rs"
                && identity.name == "Workspace"
    )
}

fn search_accepts_workspace(target: &Target) -> bool {
    matches!(
        target,
        Target::Local { role: Role::Implementation, identity, .. }
            if identity.path == "crates/katana-core/src/search/mod.rs"
                && identity.name == "search_workspace"
                && identity.raw.contains("workspace: &crate::Workspace")
    )
}
