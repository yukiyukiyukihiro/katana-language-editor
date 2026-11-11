use super::super::MembershipState;
use super::{
    CheckerRoleContract, Occurrence, RequirementRow, Role, Target, TypedFacts, source_qualifier,
};
use crate::source_closure::requirement_reference_catalog::model::{
    ReferenceForm, ReferenceKind, SelectionOutcome, SemanticUnresolved,
};

const STATUS_FILES: &[&str] = &["crates/katana-ui/src/views/top_bar/status_bar.rs"];
const TOC_FILES: &[&str] = &[
    "crates/katana-ui/src/views/panels/toc/mod.rs",
    "crates/katana-ui/src/views/panels/toc/render.rs",
];
const BREADCRUMB_FILES: &[&str] = &[
    "crates/katana-ui/src/views/app_frame/tab_toolbar.rs",
    "crates/katana-ui/src/views/app_frame/breadcrumbs.rs",
];
const DIRTY_CELL: &str = " `top_bar/status_bar.rs`, `state` dirty source reached by closure ";

const ACTIVITY_CELL: &str = " `top_bar/status_bar.rs`, source-spanned activity producer closure ";

const TOC_CELL: &str = " `views/panels/toc/{mod,render}.rs`, Toc state closure ";

const BREADCRUMB_CELL: &str =
    " `app_frame/{tab_toolbar,breadcrumbs}.rs`, tree candidate/action closure ";

fn reviewed_files(row: &RequirementRow, typed: &TypedFacts) -> Option<&'static [&'static str]> {
    match (row.requirement_id.as_str(), row.source_cell.as_str()) {
        ("status.dirty-indicator", DIRTY_CELL) if !typed.dirty_status_source.is_empty() => {
            Some(STATUS_FILES)
        }
        ("status.activity", ACTIVITY_CELL) if !typed.activity_status_source.is_empty() => {
            Some(STATUS_FILES)
        }
        ("preview.toc.active-auto-scroll", TOC_CELL) if !typed.toc_scroll_source.is_empty() => {
            Some(TOC_FILES)
        }
        ("frame.breadcrumb-navigation-family", BREADCRUMB_CELL)
            if !typed.breadcrumb_source.is_empty() =>
        {
            Some(BREADCRUMB_FILES)
        }
        _ => None,
    }
}

pub(super) fn outcome(
    row: &RequirementRow,
    occurrence: &Occurrence,
    typed: &TypedFacts,
    contract: &CheckerRoleContract,
) -> Result<Option<MembershipState>, String> {
    let Some(files) = reviewed_files(row, typed) else {
        return Ok(None);
    };
    if occurrence.ordinal == 0
        || row.occurrences.get(occurrence.ordinal) != Some(occurrence)
        || !(source_qualifier::bare_unsupported(occurrence) || state_alias(occurrence))
    {
        return Ok(None);
    }
    let selected = reviewed_file_targets(row, contract, files)?;
    Ok(selected.then_some(if occurrence.raw == "," {
        MembershipState::ReferenceSeparator
    } else {
        MembershipState::ReferenceQualifier
    }))
}

fn reviewed_file_targets(
    row: &RequirementRow,
    contract: &CheckerRoleContract,
    paths: &[&str],
) -> Result<bool, String> {
    let Some(reference) = row.occurrences.first() else {
        return Ok(false);
    };
    for path in paths {
        if !source_qualifier::has_reviewed_target(
            row,
            reference,
            contract,
            |target| matches!(target, Target::File { role: Role::File, identity } if identity.path == *path),
        )? {
            return Ok(false);
        }
    }
    Ok(true)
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
