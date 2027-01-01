use super::super::super::Selected;
use super::super::projection;
use super::{PREVIEW_GUARD, SEARCH_GUARD, SourceOutcome};

pub(super) struct MappingOutcome {
    branch_id: String,
    precondition: String,
    effect: String,
}

pub(super) fn row(selected: &Selected<'_>) -> MappingOutcome {
    let (preconditions, effect) = projection::presentation(selected);
    MappingOutcome {
        branch_id: selected.candidate.requirement_binding.branch_id.clone(),
        precondition: preconditions[1].clone(),
        effect,
    }
}

pub(super) fn matches_source(
    source: &[SourceOutcome; 2],
    branch_ids: [&str; 2],
    rows: &[MappingOutcome; 2],
) -> bool {
    source
        .iter()
        .zip(branch_ids)
        .zip(rows)
        .all(|((source, id), row)| {
            id == row.branch_id
                && row.precondition.contains("changed its revision")
                && match source.guard.as_str() {
                    PREVIEW_GUARD => {
                        source.body.contains("resolved_diagram_concurrency")
                            && source.body.contains(
                                "self.full_refresh_preview(&path, &content, true, concurrency);",
                            )
                            && row.precondition.ends_with("its path is not HTML")
                            && row.effect.contains("requests full_refresh_preview")
                    }
                    SEARCH_GUARD => {
                        source
                            .body
                            .contains("self.refresh_doc_search_matches(&content);")
                            && row.precondition.ends_with("document search is open")
                            && row.effect.contains("refreshes document search matches")
                    }
                    _ => false,
                }
        })
}

#[derive(Clone, Copy)]
pub(super) enum Column {
    Branch,
    Precondition,
    Effect,
}

pub(super) fn swap_column([preview, search]: &mut [MappingOutcome; 2], column: Column) {
    match column {
        Column::Branch => std::mem::swap(&mut preview.branch_id, &mut search.branch_id),
        Column::Precondition => std::mem::swap(&mut preview.precondition, &mut search.precondition),
        Column::Effect => std::mem::swap(&mut preview.effect, &mut search.effect),
    }
}
