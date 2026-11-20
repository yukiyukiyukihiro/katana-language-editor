use super::{ImplContext, Span, SyntaxEvidence, TypedAncestor, TypedAnchor, entry};
use std::{mem::size_of, sync::Arc};

const STRING_CAPACITY: usize = 32;
const OUTER_CAPACITY: usize = 2;
const PATH_CAPACITY: usize = 3;
const STRING_FIELDS: usize = 33;

fn string() -> String {
    let text = String::with_capacity(STRING_CAPACITY);
    assert_eq!(text.capacity(), STRING_CAPACITY);
    text
}

fn evidence() -> SyntaxEvidence {
    SyntaxEvidence {
        raw: string(),
        span: Span { start: 0, end: 0 },
        sha256: string(),
    }
}

fn implementation() -> ImplContext {
    ImplContext {
        self_type: evidence(),
        trait_path: Some(evidence()),
        generics: Some(evidence()),
        where_clause: Some(evidence()),
        negative: false,
        evidence: evidence(),
    }
}

fn ancestors() -> Vec<TypedAncestor> {
    let mut ancestors = Vec::with_capacity(OUTER_CAPACITY);
    ancestors.extend([TypedAncestor {
        kind: string(),
        name: Some(string()),
        evidence: evidence(),
        impl_context: Some(implementation()),
    }]);
    ancestors
}

fn paths() -> Vec<Vec<String>> {
    let mut paths = Vec::with_capacity(OUTER_CAPACITY);
    let mut path = Vec::with_capacity(PATH_CAPACITY);
    path.extend([string(), string()]);
    paths.extend([path]);
    paths
}

fn anchor() -> TypedAnchor {
    TypedAnchor {
        relation: string(),
        kind: string(),
        name: string(),
        syntax: evidence(),
        node_sha256: string(),
        excerpt_sha256: string(),
        ancestors: ancestors(),
        owner_paths: paths(),
        impl_context: Some(implementation()),
    }
}

#[test]
fn recursively_charges_all_optional_strings_and_spare_vector_capacity() {
    let facts = [anchor()];
    let key = "source bytes";
    let expected = key.len()
        + size_of::<(Box<str>, Arc<[TypedAnchor]>)>()
        + size_of::<TypedAnchor>()
        + OUTER_CAPACITY * size_of::<TypedAncestor>()
        + OUTER_CAPACITY * size_of::<Vec<String>>()
        + PATH_CAPACITY * size_of::<String>()
        + STRING_FIELDS * STRING_CAPACITY;
    assert_eq!(entry(key.len(), &facts), Some(expected));
    assert_eq!(entry(key.len() + 1, &facts), Some(expected + 1));
}

#[test]
fn absent_optional_fields_have_no_heap_charge() {
    let empty = SyntaxEvidence {
        raw: String::new(),
        span: Span { start: 0, end: 0 },
        sha256: String::new(),
    };
    assert_eq!(super::evidence(&empty), Some(0));
    assert_eq!(super::optional_evidence(None), Some(0));
    assert_eq!(super::implementation(None), Some(0));
    assert_eq!(super::ancestor_list(0, &[]), Some(0));
    assert_eq!(super::paths(0, &[]), Some(0));
}

#[test]
fn arithmetic_overflow_never_becomes_a_small_charge() {
    assert!(entry(0, &[]).is_some());
    assert_eq!(entry(usize::MAX, &[]), None);
    assert_eq!(super::total(&[usize::MAX, 1]), None);
    assert_eq!(super::ancestor_list(usize::MAX, &[]), None);
    assert_eq!(super::paths(usize::MAX, &[]), None);
}
