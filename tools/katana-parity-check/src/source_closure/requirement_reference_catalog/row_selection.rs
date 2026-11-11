use std::collections::BTreeSet;

use super::{
    line_ranges,
    model::{Occurrence, ReferenceKind, RequirementRow, SelectionOutcome, SemanticUnresolved},
    reference_selector::ReferenceSelector,
    rows, selection, sources,
};
use crate::source_closure::source_requirement_alias_ledger::{
    AliasEntry, REQUIREMENTS, RequirementSourceAliasLedger,
};

#[path = "directory_set.rs"]
pub(super) mod directory_set;
#[path = "file_set.rs"]
mod file_set;
#[path = "row_symbol.rs"]
mod row_symbol;
use file_set::select_file_set;

pub(super) const REQUIREMENT_COUNT: usize = 145;

pub(super) fn collect(
    aliases: &[AliasEntry],
    sources: &sources::SourceIndex,
) -> Result<Vec<RequirementRow>, String> {
    let mut rows = rows::collect(REQUIREMENTS)?;
    verify_population(&rows)?;
    for row in &mut rows {
        for occurrence in &mut row.occurrences {
            select_occurrence(&row.requirement_id, occurrence, aliases, sources)?;
        }
        row_symbol::select(row, sources)?;
    }
    Ok(rows)
}

fn verify_population(rows: &[RequirementRow]) -> Result<(), String> {
    let legacy = RequirementSourceAliasLedger::requirement_source_rows(REQUIREMENTS)?;
    let ids = rows
        .iter()
        .map(|row| &row.requirement_id)
        .collect::<BTreeSet<_>>();
    if rows.len() != REQUIREMENT_COUNT
        || ids.len() != rows.len()
        || rows.len() != legacy.len()
        || rows.iter().zip(legacy).any(|(row, old)| {
            row.requirement_id != old.requirement_id || row.source_cell.trim() != old.source_cell
        })
    {
        return Err("checker-fixed requirement rows differ from the accepted population".into());
    }
    Ok(())
}

fn select_occurrence(
    requirement_id: &str,
    occurrence: &mut Occurrence,
    aliases: &[AliasEntry],
    sources: &sources::SourceIndex,
) -> Result<(), String> {
    if occurrence.kind == ReferenceKind::Directory {
        directory_set::select(occurrence, sources)?;
        return Ok(());
    }
    if occurrence.kind == ReferenceKind::File && occurrence.content.contains(['{', '}']) {
        select_file_set(requirement_id, occurrence, aliases, sources);
        return Ok(());
    }
    let Some(selector) = ReferenceSelector::parse(occurrence) else {
        occurrence.unresolved = vec![match occurrence.kind {
            ReferenceKind::Symbol => SemanticUnresolved::ExternalMeaning,
            _ => SemanticUnresolved::UnsupportedSyntax,
        }];
        return Ok(());
    };
    match sources::exact_path(requirement_id, selector.path(), aliases, sources) {
        Ok(path) => {
            let file = sources
                .get(path)
                .ok_or("authenticated file missing from index")?;
            let lines = selector.line_range();
            select_file(occurrence, path, file, lines);
        }
        Err(reason) => {
            occurrence.selection = SelectionOutcome::Unsupported;
            occurrence.unresolved = vec![reason];
        }
    }
    Ok(())
}

fn select_file(
    occurrence: &mut Occurrence,
    path: &str,
    file: &sources::AuthenticatedFile,
    lines: Option<(usize, usize)>,
) {
    match lines {
        Some((first, last)) => {
            line_ranges::select(occurrence, path, file, first, last);
        }
        None => selection::select(occurrence, path, &file.sha256, &file.declarations),
    }
}
