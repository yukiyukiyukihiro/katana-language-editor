use super::super::MembershipState;
use super::{
    CheckerRoleContract, Occurrence, RequirementRow, Role, Target, TypedFacts, source_qualifier,
};
use crate::source_closure::requirement_reference_catalog::model::{
    ReferenceForm, ReferenceKind, SelectionOutcome, SemanticUnresolved,
};

struct SourceReference {
    ordinal: usize,
    path: &'static str,
    role: Role,
}

const fn file(ordinal: usize, path: &'static str) -> SourceReference {
    SourceReference {
        ordinal,
        path,
        role: Role::File,
    }
}

const fn implementation(ordinal: usize, path: &'static str) -> SourceReference {
    SourceReference {
        ordinal,
        path,
        role: Role::Implementation,
    }
}

const STATUS_FILES: &[SourceReference] =
    &[file(0, "crates/katana-ui/src/views/top_bar/status_bar.rs")];
const TOC_FILES: &[SourceReference] = &[
    file(0, "crates/katana-ui/src/views/panels/toc/mod.rs"),
    file(0, "crates/katana-ui/src/views/panels/toc/render.rs"),
];
const BREADCRUMB_FILES: &[SourceReference] = &[
    file(0, "crates/katana-ui/src/views/app_frame/tab_toolbar.rs"),
    file(0, "crates/katana-ui/src/views/app_frame/breadcrumbs.rs"),
];

const UNDO_ORDINAL: usize = 2;
const LOAD_ORDINAL: usize = 10;
const UNLOADED_ORDINAL: usize = 12;
const SCROLL_ORDINAL: usize = 14;
const DOCUMENT_REFERENCES: &[SourceReference] = &[
    file(0, "crates/katana-ui/src/app/action/process_document.rs"),
    file(UNDO_ORDINAL, "crates/katana-ui/src/editor_undo.rs"),
    implementation(LOAD_ORDINAL, "crates/katana-ui/src/app/image_document.rs"),
    implementation(
        UNLOADED_ORDINAL,
        "crates/katana-ui/src/app/image_document.rs",
    ),
    file(
        SCROLL_ORDINAL,
        "crates/katana-ui/src/app/document_scroll.rs",
    ),
];
const FILE_COMMANDS: &str = "crates/katana-ui/src/state/command_inventory/file_commands.rs";
const FILE_COMMAND_SYMBOL: usize = 2;
const SHORTCUT_SOURCE_ORDINAL: usize = 4;
const COMMAND_REFERENCES: &[SourceReference] = &[
    file(0, FILE_COMMANDS),
    file(
        0,
        "crates/katana-ui/src/state/command_inventory/edit_commands.rs",
    ),
    file(
        0,
        "crates/katana-ui/src/state/command_inventory/view_commands.rs",
    ),
    implementation(FILE_COMMAND_SYMBOL, FILE_COMMANDS),
    file(
        SHORTCUT_SOURCE_ORDINAL,
        "crates/katana-ui/src/shell_ui/shell_ui_shortcuts.rs",
    ),
];
const DIRTY_CELL: &str = " `top_bar/status_bar.rs`, `state` dirty source reached by closure ";

const ACTIVITY_CELL: &str = " `top_bar/status_bar.rs`, source-spanned activity producer closure ";

const TOC_CELL: &str = " `views/panels/toc/{mod,render}.rs`, Toc state closure ";

const BREADCRUMB_CELL: &str =
    " `app_frame/{tab_toolbar,breadcrumbs}.rs`, tree candidate/action closure ";

const DOCUMENT_CELL: &str = concat!(
    " `app/action/process_document.rs`, `editor_undo.rs`, tab/navigation sources reached by closure; ",
    "`crates/katana-ui/src/app/image_document.rs:ImageDocumentOps::load_or_create`, ",
    "`ImageDocumentOps::replacement_for_unloaded`; `crates/katana-ui/src/app/document_scroll.rs` ",
);
const DOCUMENT_QUALIFIERS: std::ops::RangeInclusive<usize> = 3..=9;

const COMMAND_CELL: &str = concat!(
    " `state/command_inventory/{file,edit,view}_commands.rs`, ",
    "`crates/katana-ui/src/state/command_inventory/file_commands.rs:FileCommands::get`, ",
    "`shell_ui_shortcuts.rs`, action closure ",
);

fn reviewed_files(row: &RequirementRow, typed: &TypedFacts) -> Option<&'static [SourceReference]> {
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
        ("document.multi-tab-state", DOCUMENT_CELL)
            if !typed.document_navigation_source.is_empty() =>
        {
            Some(DOCUMENT_REFERENCES)
        }
        ("shortcut.command-inventory-family", COMMAND_CELL)
            if typed.command_dispatch_source_sha256.as_deref()
                == Some(crate::source_closure::requirement_diagnostic::COMMAND_SOURCE_SHA256) =>
        {
            Some(COMMAND_REFERENCES)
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
        || (row.requirement_id == "document.multi-tab-state"
            && !DOCUMENT_QUALIFIERS.contains(&occurrence.ordinal))
        || (row.requirement_id == "shortcut.command-inventory-family"
            && occurrence.ordinal <= SHORTCUT_SOURCE_ORDINAL)
        || row.occurrences.get(occurrence.ordinal) != Some(occurrence)
        || !(source_qualifier::bare_unsupported(occurrence) || state_alias(occurrence))
    {
        return Ok(None);
    }
    let selected = reviewed_file_targets(row, contract, files)?;
    Ok(
        selected.then_some(if matches!(occurrence.raw.as_str(), "," | ";") {
            MembershipState::ReferenceSeparator
        } else {
            MembershipState::ReferenceQualifier
        }),
    )
}

fn reviewed_file_targets(
    row: &RequirementRow,
    contract: &CheckerRoleContract,
    references: &[SourceReference],
) -> Result<bool, String> {
    for reference in references {
        let Some(occurrence) = row.occurrences.get(reference.ordinal) else {
            return Ok(false);
        };
        if !source_qualifier::has_reviewed_target(row, occurrence, contract, |target| {
            reference.matches(target)
        })? {
            return Ok(false);
        }
    }
    Ok(true)
}

impl SourceReference {
    fn matches(&self, target: &Target) -> bool {
        match target {
            Target::File { role, identity } => *role == self.role && identity.path == self.path,
            Target::Local { role, identity, .. } => {
                *role == self.role && identity.path == self.path
            }
            _ => false,
        }
    }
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
