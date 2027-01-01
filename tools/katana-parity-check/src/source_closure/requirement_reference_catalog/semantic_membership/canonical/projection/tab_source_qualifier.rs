use super::{CheckerRoleContract, Occurrence, RequirementRow, Role, Target, source_qualifier};
use crate::source_closure::requirement_reference_catalog::model::{
    ReferenceForm, ReferenceKind, SelectionOutcome, SemanticUnresolved,
};

const EDITOR_FILE: &str = "crates/katana-ui/src/views/panels/editor/text_edit.rs";
const BUILDER: &str = "egui/src/widgets/text_edit/builder.rs";
const FILTER: &str = "egui/src/data/input/event_filter.rs";
const REGISTRY: &str = "fixed_katana_registry_dependency";
const WORKSPACE: &str = "fixed_katana_workspace";

struct Clause {
    requirement: &'static str,
    source_cell: &'static str,
    qualifiers: &'static [usize],
    required_targets: &'static [RequiredTarget],
}

struct RequiredTarget {
    ordinal: usize,
    role: Role,
    path: &'static str,
    origin: Option<&'static str>,
}

const fn file(ordinal: usize) -> RequiredTarget {
    RequiredTarget {
        ordinal,
        role: Role::File,
        path: EDITOR_FILE,
        origin: None,
    }
}

const fn registry(ordinal: usize, role: Role, path: &'static str) -> RequiredTarget {
    RequiredTarget {
        ordinal,
        role,
        path,
        origin: Some(REGISTRY),
    }
}

const CLAUSES: &[Clause] = &[
    Clause {
        requirement: "text.tab-not-editor-indent",
        source_cell: " KatanA `text_edit.rs` uses plain `TextEdit::multiline`; locked `egui 0.36.1` default `EventFilter { tab: false }` ",
        qualifiers: &[0, 2, 3, 5, 6, 7, 8],
        required_targets: &[
            file(1),
            registry(4, Role::ExternalDefinition, BUILDER),
            RequiredTarget {
                ordinal: 4,
                role: Role::ExternalInvocation,
                path: EDITOR_FILE,
                origin: Some(WORKSPACE),
            },
            registry(9, Role::DataConstruction, BUILDER),
        ],
    },
    Clause {
        requirement: "text.shift-tab-not-editor-unindent",
        source_cell: " `crates/katana-ui/src/views/panels/editor/text_edit.rs`; locked `egui::TextEdit` default `EventFilter { tab: false }` and `EventFilter::matches` ",
        qualifiers: &[1, 2, 4, 6],
        required_targets: &[
            file(0),
            registry(3, Role::ExternalDefinition, BUILDER),
            registry(5, Role::DataConstruction, BUILDER),
            registry(7, Role::ExternalDefinition, FILTER),
        ],
    },
];

pub(super) fn is_reviewed(
    row: &RequirementRow,
    occurrence: &Occurrence,
    contract: &CheckerRoleContract,
) -> Result<bool, String> {
    let Some(clause) = CLAUSES.iter().find(|clause| {
        clause.requirement == row.requirement_id && clause.source_cell == row.source_cell
    }) else {
        return Ok(false);
    };
    if !clause.qualifiers.contains(&occurrence.ordinal)
        || row.occurrences.get(occurrence.ordinal) != Some(occurrence)
        || !(source_qualifier::bare_unsupported(occurrence)
            || package_version_reference(occurrence))
    {
        return Ok(false);
    }
    for target in clause.required_targets {
        let Some(reference) = row.occurrences.get(target.ordinal) else {
            return Ok(false);
        };
        if !source_qualifier::has_reviewed_target(row, reference, contract, |found| {
            target.matches(found)
        })? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn package_version_reference(occurrence: &Occurrence) -> bool {
    occurrence.raw == "`egui 0.36.1`"
        && occurrence.content == "egui 0.36.1"
        && occurrence.form == ReferenceForm::CodeSpan
        && occurrence.kind == ReferenceKind::Unknown
        && occurrence.selection == SelectionOutcome::Unsupported
        && occurrence.file.is_none()
        && occurrence.files.is_empty()
        && occurrence.candidates.is_empty()
        && occurrence.unresolved.as_slice() == [SemanticUnresolved::UnsupportedSyntax]
}

impl RequiredTarget {
    fn matches(&self, found: &Target) -> bool {
        match found {
            Target::File { role, identity } => {
                *role == self.role && identity.path == self.path && self.origin.is_none()
            }
            Target::Typed { role, identity, .. } => {
                *role == self.role
                    && identity.path == self.path
                    && Some(identity.origin.as_str()) == self.origin
            }
            _ => false,
        }
    }
}
