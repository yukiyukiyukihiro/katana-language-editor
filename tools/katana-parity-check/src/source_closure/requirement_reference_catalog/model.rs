use serde::{Deserialize, Serialize};

pub(super) use super::line_ranges::FileLineRangeIdentity;

pub(super) const SCHEMA: &str = "kle.requirement-reference-catalog.v2";
pub(super) const RULE_REVISION: &str = "local-declaration-occurrence-v6";

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ReferenceKind {
    File,
    Directory,
    Symbol,
    FileAndSymbol,
    FileLineRange,
    Unknown,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ReferenceForm {
    Bare,
    CodeSpan,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum SelectionOutcome {
    FileOnly,
    FileLineRange,
    FileSet,
    UniqueSyntacticCandidate,
    NoCandidate,
    MultipleCandidates,
    Unsupported,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum SemanticUnresolved {
    TypeAlias,
    Import,
    Dispatch,
    ControlFlow,
    MacroExpansion,
    ExecutionEffect,
    ExternalMeaning,
    UnsupportedSyntax,
    LineRangeOutOfBounds,
    PathNotAuthenticated,
    AmbiguousPath,
    NoDeclaration,
    MultipleDeclarations,
    GenericIdentity,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Catalog {
    pub(super) schema: String,
    pub(super) rule_revision: String,
    pub(super) diagnostic_only: bool,
    pub(super) execution: bool,
    pub(super) passing: bool,
    pub(super) source_closure_sha256: String,
    pub(super) source_anchor_sha256: String,
    pub(super) requirements_sha256: String,
    pub(super) katana_revision: String,
    #[serde(deserialize_with = "super::artifact_root::deserialize")]
    pub(super) root: super::super::root_model::ManifestRoot,
    pub(super) alias_ledger_sha256: String,
    pub(super) cargo_lock_sha256: String,
    pub(super) rows: Vec<RequirementRow>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct RequirementRow {
    pub(in crate::source_closure) requirement_id: String,
    pub(in crate::source_closure) row_span: Span,
    pub(in crate::source_closure) raw_row: String,
    pub(super) source_cell: String,
    pub(super) source_cell_span: Span,
    pub(in crate::source_closure) occurrences: Vec<Occurrence>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct Occurrence {
    pub(super) ordinal: usize,
    pub(super) raw: String,
    pub(in crate::source_closure) content: String,
    pub(super) kind: ReferenceKind,
    pub(super) form: ReferenceForm,
    pub(super) delimiter_width: Option<usize>,
    pub(super) cell_span: Span,
    pub(super) content_span: Span,
    pub(super) document_span: Span,
    pub(in crate::source_closure) document_content_span: Span,
    pub(super) file: Option<FileIdentity>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) files: Vec<FileIdentity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) line_range: Option<FileLineRangeIdentity>,
    pub(super) candidates: Vec<Candidate>,
    pub(super) selection: SelectionOutcome,
    pub(super) unresolved: Vec<SemanticUnresolved>,
}

impl Occurrence {
    pub(super) fn authenticated_files(&self) -> impl Iterator<Item = &FileIdentity> {
        self.file.iter().chain(&self.files)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FileIdentity {
    pub(super) path: String,
    pub(super) sha256: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Candidate {
    pub(super) path: String,
    pub(super) file_sha256: String,
    pub(super) name: String,
    pub(super) kind: DeclarationKind,
    pub(super) ancestors: Vec<Ancestor>,
    pub(super) owner_paths: Vec<Vec<String>>,
    pub(super) impl_context: Option<ImplContext>,
    pub(super) span: Span,
    pub(super) node_sha256: String,
    pub(super) raw: String,
    pub(super) unresolved: Vec<SemanticUnresolved>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct ImplContext {
    pub(in crate::source_closure) self_type: SyntaxEvidence,
    pub(in crate::source_closure) trait_path: Option<SyntaxEvidence>,
    pub(in crate::source_closure) generics: Option<SyntaxEvidence>,
    pub(in crate::source_closure) where_clause: Option<SyntaxEvidence>,
    pub(in crate::source_closure) negative: bool,
    pub(in crate::source_closure) evidence: SyntaxEvidence,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum DeclarationKind {
    FreeFunction,
    TestDeclaration,
    ImplMethod,
    TraitMethod,
    EnumVariant,
    StructDeclaration,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::source_closure) enum AncestorKind {
    Module,
    Enum,
    Trait,
    Implementation,
    Function,
    Block,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct Ancestor {
    pub(in crate::source_closure) kind: AncestorKind,
    pub(in crate::source_closure) name: Option<String>,
    pub(in crate::source_closure) evidence: SyntaxEvidence,
    pub(in crate::source_closure) impl_context: Option<ImplContext>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct SyntaxEvidence {
    pub(in crate::source_closure) raw: String,
    pub(in crate::source_closure) span: Span,
    pub(in crate::source_closure) sha256: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct Span {
    pub(in crate::source_closure) start: usize,
    pub(in crate::source_closure) end: usize,
}
