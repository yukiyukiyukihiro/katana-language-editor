use super::super::{
    declarations,
    model::{ReferenceKind, SelectionOutcome, SemanticUnresolved},
    reference_selector::ReferenceSelector,
    selection,
    sources::{self, AuthenticatedFile, SourceIndex},
};
use crate::source_closure::fingerprint::sha256_hex;

#[test]
fn nested_rust_suffix_directories_keep_terminal_file_and_full_owner() -> Result<(), String> {
    let source = "mod nested { impl Owner { fn run(&self) {} } } impl Other { fn run(&self) {} }";
    let hash = sha256_hex(source.as_bytes());
    for path in ["src/cache.rs/helpers.rs", "src/cache.rs/more.rs/helpers.rs"] {
        let candidates = declarations::collect(path, source, &hash)?;
        let mut index = SourceIndex::new();
        index.insert(
            path.into(),
            AuthenticatedFile {
                source_utf8: String::new(),
                sha256: hash.clone(),
                declarations: candidates,
            },
        );
        for separator in [":", "::"] {
            let mut item = super::occurrence(&format!("{path}{separator}nested::Owner::run"))?;
            assert_nested_owner_resolves(&mut item, path, &index)?;
        }
        let file = index.get(path).ok_or("missing file")?;
        for owner in ["Owner", "nested::Other", "outer::nested::Owner"] {
            let mut item = super::occurrence(&format!("{path}::{owner}::run"))?;
            selection::select(&mut item, path, &hash, &file.declarations);
            assert_eq!(item.selection, SelectionOutcome::NoCandidate);
            assert_eq!(item.unresolved, vec![SemanticUnresolved::NoDeclaration]);
            assert!(item.candidates.is_empty());
        }
    }
    Ok(())
}

#[test]
fn file_only_uses_whole_path_and_unknown_forms_are_not_selectors() -> Result<(), String> {
    for path in [
        "file.rs",
        "src/cache.rs/helpers.rs",
        "src/cache.rs/more.rs/helpers.rs",
    ] {
        let mut item = super::occurrence(path)?;
        assert_eq!(item.kind, ReferenceKind::File);
        let selector = ReferenceSelector::parse(&item).ok_or("missing file selector")?;
        assert_eq!(selector.path(), path);
        assert_eq!(selector.symbol(), None);
        selection::select(&mut item, path, "hash", &[]);
        assert_eq!(item.selection, SelectionOutcome::FileOnly);
        assert_eq!(item.file.ok_or("missing file identity")?.path, path);
        assert_eq!(item.unresolved, vec![SemanticUnresolved::ExecutionEffect]);
    }
    for query in [
        "src/**",
        "Owner::run",
        "file.rs:",
        "file.rs:::run",
        "mystery",
    ] {
        let item = super::occurrence(query)?;
        assert!(ReferenceSelector::parse(&item).is_none(), "{query}");
    }
    Ok(())
}

#[test]
fn nested_file_queries_never_search_suffixes_or_implicit_prefixes() -> Result<(), String> {
    let mut index = SourceIndex::new();
    index.insert(
        "crates/src/cache.rs/helpers.rs".into(),
        AuthenticatedFile {
            source_utf8: String::new(),
            sha256: "hash".into(),
            declarations: Vec::new(),
        },
    );
    for query in [
        "src/cache.rs/helpers.rs::Owner::run",
        "helpers.rs:Owner::run",
    ] {
        let item = super::occurrence(query)?;
        let selector = ReferenceSelector::parse(&item).ok_or("missing selector")?;
        assert_eq!(
            sources::exact_path("R1", selector.path(), &[], &index),
            Err(SemanticUnresolved::PathNotAuthenticated)
        );
    }
    Ok(())
}

fn assert_nested_owner_resolves(
    item: &mut super::super::model::Occurrence,
    path: &str,
    index: &SourceIndex,
) -> Result<(), String> {
    let selector = ReferenceSelector::parse(item).ok_or("missing selector")?;
    assert_eq!(selector.path(), path);
    assert_eq!(selector.symbol(), Some("nested::Owner::run"));
    let canonical = sources::exact_path("R1", selector.path(), &[], index)
        .map_err(|reason| format!("{reason:?}"))?;
    let file = index.get(canonical).ok_or("missing canonical file")?;
    selection::select(item, canonical, &file.sha256, &file.declarations);
    assert_eq!(item.selection, SelectionOutcome::UniqueSyntacticCandidate);
    assert_eq!(item.candidates.len(), 1);
    Ok(())
}
