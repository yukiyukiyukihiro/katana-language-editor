use super::super::test_support::{fixture, rejects};
use crate::source_closure::edge_model::LexicalResolutionStatus;

#[path = "branch_forgery.rs"]
mod forgery;

use forgery::{forge_nested, scoped_site_matches};

#[test]
fn coherent_owner_and_branch_id_forgery_is_rejected_by_actual_ast_owner() -> Result<(), String> {
    for symbol in ["outer::sibling", "invented::owner"] {
        let mut changed = fixture()?;
        let original_id = changed.branch("outer::nested")?.branch_id.clone();
        let forged_id = forge_nested(&mut changed, |edge| {
            edge.from_symbol = symbol.into();
        })?;
        assert_ne!(forged_id, original_id);
        assert!(!scoped_site_matches(&changed, &forged_id)?);
        rejects(&changed, "no exact AST kind/span site")?;
    }
    Ok(())
}

#[test]
fn structural_edge_cannot_claim_a_target_path_at_a_valid_ast_site() -> Result<(), String> {
    let mut changed = fixture()?;
    let original_id = changed.branch("outer::nested")?.branch_id.clone();
    let id = forge_nested(&mut changed, |edge| {
        edge.to_path = Some("src/plain.rs".into());
    })?;
    assert_eq!(id, original_id);
    assert!(!scoped_site_matches(&changed, &id)?);
    rejects(&changed, "no exact AST kind/span site")
}

#[test]
fn structural_edge_cannot_claim_lexical_resolution_at_a_valid_ast_site() -> Result<(), String> {
    for status in [
        LexicalResolutionStatus::Local,
        LexicalResolutionStatus::Unresolved,
        LexicalResolutionStatus::Ambiguous,
        LexicalResolutionStatus::AmbiguousAlias,
    ] {
        let mut changed = fixture()?;
        let original_id = changed.branch("outer::nested")?.branch_id.clone();
        let id = forge_nested(&mut changed, |edge| {
            edge.lexical_resolution = Some(status);
        })?;
        assert_eq!(id, original_id);
        assert!(!scoped_site_matches(&changed, &id)?);
        rejects(&changed, "no exact AST kind/span site")?;
    }
    Ok(())
}

#[test]
fn coherent_span_file_and_branch_id_forgery_is_rejected_before_reconstruction() -> Result<(), String>
{
    let mut changed = fixture()?;
    let original_id = changed.branch("outer::nested")?.branch_id.clone();
    let id = forge_nested(&mut changed, |edge| {
        edge.span = edge
            .span
            .replacen("katana:src/nested.rs:", "katana:src/plain.rs:", 1);
    })?;
    assert_ne!(id, original_id);
    let edge = &changed
        .catalog
        .branches
        .iter()
        .find(|branch| branch.branch_id == id)
        .ok_or("forged edge absent")?
        .edge;
    assert_eq!(edge.from_file, "src/nested.rs");
    assert!(edge.span.starts_with("katana:src/plain.rs:"));
    assert!(scoped_site_matches(&changed, &id)?);
    rejects(&changed, "span source file/coordinates mismatch")
}
