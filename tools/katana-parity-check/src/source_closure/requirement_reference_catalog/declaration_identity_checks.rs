use super::super::super::{model::SelectionOutcome, selection};
use super::super::occurrence;
use crate::source_closure::fingerprint::sha256_hex;

pub(super) fn assert_enum_variant(
    source: &str,
    hash: &str,
    candidates: &[super::super::super::model::Candidate],
    owner: &str,
    variant: &str,
) -> Result<(), String> {
    let mut occurrence = occurrence(&format!("file.rs::{owner}::{variant}"))?;
    selection::select(&mut occurrence, "file.rs", hash, candidates);
    assert_eq!(occurrence.candidates.len(), 1, "{owner}::{variant}");
    assert_enum_identity(source, hash, owner, variant, &occurrence);
    Ok(())
}

fn assert_enum_identity(
    source: &str,
    hash: &str,
    owner: &str,
    variant: &str,
    occurrence: &super::super::super::model::Occurrence,
) {
    use super::super::super::model::{DeclarationKind, SemanticUnresolved};
    let candidate = &occurrence.candidates[0];
    assert_eq!(candidate.name, variant);
    assert_eq!(candidate.kind, DeclarationKind::EnumVariant);
    assert_eq!(candidate.owner_paths, vec![vec![owner.to_owned()]]);
    assert_eq!(candidate.path, "file.rs");
    assert_eq!(candidate.file_sha256, hash);
    assert_eq!(
        source.get(candidate.span.start..candidate.span.end),
        Some(candidate.raw.as_str())
    );
    assert_eq!(candidate.node_sha256, sha256_hex(candidate.raw.as_bytes()));
    assert!(
        candidate
            .unresolved
            .contains(&SemanticUnresolved::ExecutionEffect)
    );
    assert!(
        occurrence
            .unresolved
            .contains(&SemanticUnresolved::ExecutionEffect)
    );
}

pub(super) fn assert_workspace_struct(
    source: &str,
    hash: &str,
    candidates: &[super::super::super::model::Candidate],
) -> Result<(), String> {
    let mut occurrence = occurrence("file.rs::Workspace")?;
    selection::select(&mut occurrence, "file.rs", hash, candidates);
    assert_eq!(
        occurrence.selection,
        SelectionOutcome::UniqueSyntacticCandidate
    );
    assert_eq!(occurrence.candidates.len(), 1);
    assert_workspace_identity(source, hash, &occurrence);
    Ok(())
}

fn assert_workspace_identity(
    source: &str,
    hash: &str,
    occurrence: &super::super::super::model::Occurrence,
) {
    use super::super::super::model::{DeclarationKind, SemanticUnresolved};
    let candidate = &occurrence.candidates[0];
    assert_eq!(candidate.name, "Workspace");
    assert_eq!(candidate.kind, DeclarationKind::StructDeclaration);
    assert_eq!(candidate.owner_paths, vec![Vec::<String>::new()]);
    assert_eq!(candidate.path, "file.rs");
    assert_eq!(candidate.file_sha256, hash);
    assert_eq!(
        source.get(candidate.span.start..candidate.span.end),
        Some(candidate.raw.as_str())
    );
    assert_eq!(candidate.raw, source.trim_end());
    assert_eq!(candidate.node_sha256, sha256_hex(candidate.raw.as_bytes()));
    assert!(
        candidate
            .unresolved
            .contains(&SemanticUnresolved::ExecutionEffect)
    );
    assert!(
        occurrence
            .unresolved
            .contains(&SemanticUnresolved::ExecutionEffect)
    );
}

pub(super) fn assert_generic_selection(
    hash: &str,
    candidates: &[super::super::super::model::Candidate],
) -> Result<(), String> {
    use super::super::super::model::SemanticUnresolved;

    let mut generic = occurrence("file.rs::a::Ops::go")?;
    selection::select(&mut generic, "file.rs", hash, candidates);
    assert_eq!(
        generic.selection,
        SelectionOutcome::UniqueSyntacticCandidate
    );
    assert!(
        generic
            .unresolved
            .contains(&SemanticUnresolved::GenericIdentity)
    );
    Ok(())
}
