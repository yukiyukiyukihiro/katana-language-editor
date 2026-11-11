use super::super::{
    declaration_context, declarations,
    model::{Ancestor, AncestorKind, SelectionOutcome},
    selection,
    source_text::SourceText,
};
use crate::source_closure::fingerprint::sha256_hex;

#[path = "declaration_identity_checks.rs"]
mod identity_checks;
use identity_checks::{assert_enum_variant, assert_generic_selection, assert_workspace_struct};

const SOURCE: &str = "trait Ops { fn go(&self); }
impl<T> Remote<T> { fn go(&self) {} }
impl<T> Ops for Remote<T> where T: Copy { fn go(&self) {} }
impl<U> a::Ops<U> for Remote<U> where U: Clone { fn go(&self) {} }
impl<'a> Ops for Borrowed<'a> { fn go(&self) {} }
mod nested { impl<T> Remote<T> { fn go(&self) {} } }
fn outer() { { fn same() {} } { fn same() {} } }
";

#[test]
fn complete_query_owner_keeps_all_trait_and_generic_variants() -> Result<(), String> {
    let sha = sha256_hex(SOURCE.as_bytes());
    let candidates = declarations::collect("file.rs", SOURCE, &sha)?;
    for (query, count) in [
        ("Remote::go", 3),
        ("Ops::go", 3),
        ("a::Ops::go", 1),
        ("nested::Remote::go", 1),
        ("go", 0),
    ] {
        let mut item = super::occurrence(&format!("file.rs::{query}"))?;
        selection::select(&mut item, "file.rs", &sha, &candidates);
        assert_eq!(item.candidates.len(), count, "{query}");
        if count > 1 {
            assert_eq!(item.selection, SelectionOutcome::MultipleCandidates);
        }
        assert!(!item.unresolved.is_empty());
    }
    assert_generic_selection(&sha, &candidates)?;
    assert!(!SOURCE.contains("struct Remote"));
    Ok(())
}

#[test]
fn authenticated_enum_variant_references_select_only_the_named_owner() -> Result<(), String> {
    use super::super::model::SemanticUnresolved;

    let source = "enum AppAction { ReplaceText, ToggleTaskList }\nenum OtherAction { ReplaceText, ToggleTaskList }\n";
    let hash = sha256_hex(source.as_bytes());
    let candidates = declarations::collect("file.rs", source, &hash)?;
    for (owner, variant) in [
        ("AppAction", "ReplaceText"),
        ("AppAction", "ToggleTaskList"),
    ] {
        assert_enum_variant(source, &hash, &candidates, owner, variant)?;
    }
    let mut other = super::occurrence("file.rs::OtherAction::ReplaceText")?;
    selection::select(&mut other, "file.rs", &hash, &candidates);
    assert_eq!(other.candidates.len(), 1);
    assert_eq!(
        other.candidates[0].owner_paths,
        vec![vec!["OtherAction".to_owned()]]
    );
    assert_ne!(other.candidates[0].span, candidates[0].span);
    assert!(
        other
            .unresolved
            .contains(&SemanticUnresolved::ExecutionEffect)
    );
    Ok(())
}

#[test]
fn named_workspace_struct_reference_is_authenticated_source_only_declaration() -> Result<(), String>
{
    let source = "pub struct Workspace { value: bool }\n";
    let hash = sha256_hex(source.as_bytes());
    let candidates = declarations::collect("file.rs", source, &hash)?;
    assert_workspace_struct(source, &hash, &candidates)?;
    Ok(())
}

#[test]
fn test_attributed_free_functions_are_source_only_test_declarations() -> Result<(), String> {
    use super::super::model::{DeclarationKind, SemanticUnresolved};

    let source = "#[test]\nfn checks_catalog() {}\nfn ordinary() {}\n";
    let hash = sha256_hex(source.as_bytes());
    let candidates = declarations::collect("file.rs", source, &hash)?;
    let test = candidates
        .iter()
        .find(|candidate| candidate.name == "checks_catalog")
        .ok_or("missing test declaration")?;
    assert_eq!(test.kind, DeclarationKind::TestDeclaration);
    assert!(
        test.unresolved
            .contains(&SemanticUnresolved::ExecutionEffect)
    );
    assert_eq!(test.raw, "#[test]\nfn checks_catalog() {}");
    let ordinary = candidates
        .iter()
        .find(|candidate| candidate.name == "ordinary")
        .ok_or("missing ordinary function")?;
    assert_eq!(ordinary.kind, DeclarationKind::FreeFunction);
    Ok(())
}

#[test]
fn same_body_nodes_have_distinct_structured_ancestors_and_context_hashes() -> Result<(), String> {
    let source = format!(
        "const LABEL: &str = \"日本語\";\r\n{}",
        SOURCE.replace('\n', "\r\n")
    );
    let hash = sha256_hex(source.as_bytes());
    let candidates = declarations::collect("file.rs", &source, &hash)?;
    let same = candidates
        .iter()
        .filter(|item| item.name == "same")
        .collect::<Vec<_>>();
    assert_eq!(same.len(), 2);
    assert_eq!(same[0].node_sha256, same[1].node_sha256);
    assert_ne!(same[0].span, same[1].span);
    assert_ne!(same[0].ancestors, same[1].ancestors);
    for candidate in candidates {
        assert_eq!(candidate.file_sha256, hash);
        assert_eq!(
            source.get(candidate.span.start..candidate.span.end),
            Some(candidate.raw.as_str())
        );
        assert_eq!(candidate.node_sha256, sha256_hex(candidate.raw.as_bytes()));
        for ancestor in candidate.ancestors {
            assert_ancestor_evidence(&source, ancestor);
        }
    }
    Ok(())
}

fn assert_ancestor_evidence(source: &str, ancestor: Ancestor) {
    let node = ancestor.evidence;
    assert_eq!(
        source.get(node.span.start..node.span.end),
        Some(node.raw.as_str())
    );
    assert_eq!(node.sha256, sha256_hex(node.raw.as_bytes()));
    let Some(context) = ancestor.impl_context else {
        return;
    };
    assert_eq!(ancestor.kind, AncestorKind::Implementation);
    assert_eq!(context.evidence, node);
    for component in [
        Some(context.self_type),
        context.trait_path,
        context.generics,
        context.where_clause,
    ]
    .into_iter()
    .flatten()
    {
        assert_eq!(
            source.get(component.span.start..component.span.end),
            Some(component.raw.as_str())
        );
        assert_eq!(component.sha256, sha256_hex(component.raw.as_bytes()));
    }
}

#[test]
fn impl_context_retains_type_arguments_where_negative_and_exact_raw_evidence() -> Result<(), String>
{
    let text = "impl<T> !a::Marker<T> for Remote<T> where T: Copy {}";
    let syntax = syn::parse_str::<syn::ItemImpl>(text).map_err(|error| error.to_string())?;
    let file = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &file)?;
    let context = declaration_context::implementation(&source, &syntax)?;
    assert_eq!(context.self_type.raw, "Remote<T>");
    assert_eq!(
        context.trait_path.ok_or("missing trait")?.raw,
        "a::Marker<T>"
    );
    assert!(
        context
            .generics
            .ok_or("missing generics")?
            .raw
            .contains("<T>")
    );
    assert_eq!(
        context.where_clause.ok_or("missing where")?.raw,
        "where T: Copy"
    );
    assert!(context.negative);
    assert_eq!(context.evidence.raw, text);
    assert_eq!(context.evidence.sha256, sha256_hex(text.as_bytes()));
    Ok(())
}
