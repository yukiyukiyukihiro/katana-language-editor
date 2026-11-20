use crate::source_closure::{
    requirement_reference_catalog::model::{ImplContext, Span, SyntaxEvidence},
    source_anchor::typed_context::{TypedAncestor, TypedAnchor},
};
use std::{mem::size_of, sync::Arc};

pub(super) fn entry(key_bytes: usize, facts: &[TypedAnchor]) -> Option<usize> {
    let base = total(&[
        key_bytes,
        size_of::<(Box<str>, Arc<[TypedAnchor]>)>(),
        facts.len().checked_mul(size_of::<TypedAnchor>())?,
    ])?;
    facts
        .iter()
        .try_fold(base, |bytes, fact| bytes.checked_add(anchor(fact)?))
}

fn total(parts: &[usize]) -> Option<usize> {
    parts
        .iter()
        .try_fold(0usize, |bytes, part| bytes.checked_add(*part))
}

fn anchor(fact: &TypedAnchor) -> Option<usize> {
    /* WHY: DTO field追加時に再帰chargeの追加漏れをcompile errorで検出する。 */
    let TypedAnchor {
        relation,
        kind,
        name,
        syntax,
        node_sha256,
        excerpt_sha256,
        ancestors,
        owner_paths,
        impl_context,
    } = fact;
    total(&[
        relation.capacity(),
        kind.capacity(),
        name.capacity(),
        evidence(syntax)?,
        node_sha256.capacity(),
        excerpt_sha256.capacity(),
        ancestor_list(ancestors.capacity(), ancestors)?,
        paths(owner_paths.capacity(), owner_paths)?,
        implementation(impl_context.as_ref())?,
    ])
}

fn ancestor_list(capacity: usize, facts: &[TypedAncestor]) -> Option<usize> {
    let base = capacity.checked_mul(size_of::<TypedAncestor>())?;
    facts
        .iter()
        .try_fold(base, |bytes, fact| bytes.checked_add(ancestor(fact)?))
}

fn ancestor(fact: &TypedAncestor) -> Option<usize> {
    let TypedAncestor {
        kind,
        name,
        evidence: syntax,
        impl_context,
    } = fact;
    total(&[
        kind.capacity(),
        name.as_ref().map_or(0, String::capacity),
        evidence(syntax)?,
        implementation(impl_context.as_ref())?,
    ])
}

fn paths(capacity: usize, paths: &[Vec<String>]) -> Option<usize> {
    let base = capacity.checked_mul(size_of::<Vec<String>>())?;
    paths.iter().try_fold(base, |bytes, path| {
        let inline = path.capacity().checked_mul(size_of::<String>())?;
        let strings = path
            .iter()
            .try_fold(inline, |sum, part| sum.checked_add(part.capacity()))?;
        bytes.checked_add(strings)
    })
}

fn implementation(context: Option<&ImplContext>) -> Option<usize> {
    let Some(context) = context else {
        return Some(0);
    };
    let ImplContext {
        self_type,
        trait_path,
        generics,
        where_clause,
        negative: _,
        evidence: syntax,
    } = context;
    total(&[
        evidence(self_type)?,
        optional_evidence(trait_path.as_ref())?,
        optional_evidence(generics.as_ref())?,
        optional_evidence(where_clause.as_ref())?,
        evidence(syntax)?,
    ])
}

fn optional_evidence(syntax: Option<&SyntaxEvidence>) -> Option<usize> {
    match syntax {
        Some(syntax) => evidence(syntax),
        None => Some(0),
    }
}

fn evidence(syntax: &SyntaxEvidence) -> Option<usize> {
    let SyntaxEvidence { raw, span, sha256 } = syntax;
    let Span { start: _, end: _ } = span;
    total(&[raw.capacity(), sha256.capacity()])
}

#[cfg(test)]
#[path = "size_tests.rs"]
mod tests;
