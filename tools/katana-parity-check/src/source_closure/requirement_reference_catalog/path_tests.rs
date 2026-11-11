use super::super::{
    model::SemanticUnresolved,
    sources::{self, AuthenticatedFile, SourceIndex},
};
use crate::source_closure::source_requirement_alias_ledger::AliasEntry;

#[test]
fn direct_canonical_files_are_independent_of_alias_catalog_and_short_files_are_not() {
    let mut index = SourceIndex::new();
    for path in ["src/one.rs", "other/one.rs", "standalone.rs", "src/new.rs"] {
        index.insert(
            path.into(),
            AuthenticatedFile {
                source_utf8: String::new(),
                sha256: "hash".into(),
                declarations: Vec::new(),
            },
        );
    }
    let aliases = vec![AliasEntry {
        requirement_id: "R1".into(),
        short_reference: "one.rs".into(),
        source_path: "src/one.rs".into(),
    }];
    assert_direct_paths(&aliases, &index);
    assert_alias_paths(&aliases, &index);
}

#[test]
fn documented_abbreviations_resolve_only_in_authenticated_index() {
    let inputs = [
        (
            "state/app_state_impl.rs",
            "crates/katana-ui/src/state/app_state_impl.rs",
        ),
        (
            "tests/integration/editor/layout_persistence.rs",
            "crates/katana-ui/tests/integration/editor/layout_persistence.rs",
        ),
        (
            "app_frame/ui.rs",
            "crates/katana-ui/src/views/app_frame/ui.rs",
        ),
    ];
    for (reference, canonical) in inputs {
        assert_admitted_abbreviation(reference, canonical);
    }
}

fn assert_admitted_abbreviation(reference: &str, canonical: &str) {
    let mut index = SourceIndex::new();
    assert_eq!(
        sources::exact_path("R1", reference, &[], &index),
        Err(SemanticUnresolved::PathNotAuthenticated)
    );
    index.insert(
        canonical.into(),
        AuthenticatedFile {
            source_utf8: String::new(),
            sha256: "hash".into(),
            declarations: Vec::new(),
        },
    );
    assert_eq!(
        sources::exact_path("R1", reference, &[], &index),
        Ok(canonical)
    );
}

#[test]
fn abbreviated_reference_rejects_traversal_or_suffix_inference() {
    let index = SourceIndex::from([(
        "crates/katana-ui/src/state/app_state_impl.rs".into(),
        AuthenticatedFile {
            source_utf8: String::new(),
            sha256: "hash".into(),
            declarations: Vec::new(),
        },
    )]);
    for reference in [
        "../state/app_state_impl.rs",
        "state//app_state_impl.rs",
        "views/../state/app_state_impl.rs",
        "state/{app_state_impl,other}.rs",
        "app_state_impl.rs",
        "unknown/app_state_impl.rs",
    ] {
        assert_eq!(
            sources::exact_path("R1", reference, &[], &index),
            Err(SemanticUnresolved::PathNotAuthenticated)
        );
    }
}

#[test]
fn both_file_symbol_separators_keep_the_same_full_owner_query() -> Result<(), String> {
    let text = "mod nested { impl<T> outside::Remote<T> { fn run(&self) {} } }";
    let hash = crate::source_closure::fingerprint::sha256_hex(text.as_bytes());
    let candidates = super::super::declarations::collect("file.rs", text, &hash)?;
    for query in [
        "file.rs:outside::Remote::run",
        "file.rs::outside::Remote::run",
    ] {
        let mut item = super::occurrence(query)?;
        super::super::selection::select(&mut item, "file.rs", &hash, &candidates);
        assert_eq!(item.candidates.len(), 1);
    }
    let mut item = super::occurrence("file.rs::Remote::run")?;
    super::super::selection::select(&mut item, "file.rs", &hash, &candidates);
    assert!(item.candidates.is_empty());
    Ok(())
}

fn assert_direct_paths(aliases: &[AliasEntry], index: &SourceIndex) {
    assert_eq!(
        sources::exact_path("R2", "src/new.rs", aliases, index),
        Ok("src/new.rs")
    );
    assert_eq!(
        sources::exact_path("R2", "standalone.rs", aliases, index),
        Ok("standalone.rs")
    );
}

fn assert_alias_paths(aliases: &[AliasEntry], index: &SourceIndex) {
    assert_eq!(
        sources::exact_path("R1", "one.rs", aliases, index),
        Ok("src/one.rs")
    );
    for query in [
        "one.rs",
        "one",
        "../src/one.rs",
        "{src,other}/one.rs",
        "src/**",
    ] {
        assert_eq!(
            sources::exact_path("R2", query, aliases, index),
            Err(SemanticUnresolved::PathNotAuthenticated)
        );
    }
    let mut duplicate = aliases.to_vec();
    duplicate.push(AliasEntry {
        requirement_id: "R1".into(),
        short_reference: "one.rs".into(),
        source_path: "other/one.rs".into(),
    });
    assert_eq!(
        sources::exact_path("R1", "one.rs", &duplicate, index),
        Err(SemanticUnresolved::AmbiguousPath)
    );
}
