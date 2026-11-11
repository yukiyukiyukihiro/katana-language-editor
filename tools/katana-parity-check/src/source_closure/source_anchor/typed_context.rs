use crate::source_closure::requirement_reference_catalog::{
    declaration_context::{implementation, owner_paths},
    model::{Ancestor, AncestorKind, ImplContext, SyntaxEvidence},
    source_text::SourceText,
};
use proc_macro2::Span;
use serde::{Deserialize, Serialize};
use syn::spanned::Spanned;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct TypedAncestor {
    pub(in crate::source_closure) kind: String,
    pub(in crate::source_closure) name: Option<String>,
    pub(in crate::source_closure) evidence: SyntaxEvidence,
    pub(in crate::source_closure) impl_context: Option<ImplContext>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct TypedAnchor {
    pub(in crate::source_closure) relation: String,
    pub(in crate::source_closure) kind: String,
    pub(in crate::source_closure) name: String,
    pub(in crate::source_closure) syntax: SyntaxEvidence,
    pub(in crate::source_closure) node_sha256: String,
    pub(in crate::source_closure) excerpt_sha256: String,
    pub(in crate::source_closure) ancestors: Vec<TypedAncestor>,
    pub(in crate::source_closure) owner_paths: Vec<Vec<String>>,
    pub(in crate::source_closure) impl_context: Option<ImplContext>,
}

pub(super) struct TypedContext<'a> {
    source: SourceText<'a>,
    ancestors: Vec<TypedAncestor>,
    pub(super) facts: Vec<TypedAnchor>,
}
impl<'a> TypedContext<'a> {
    pub(super) fn new(source: &'a str, syntax: &syn::File) -> Result<Self, String> {
        Ok(Self {
            source: SourceText::new(source, syntax)?,
            ancestors: Vec::new(),
            facts: Vec::new(),
        })
    }
    pub(super) fn enter(
        &mut self,
        kind: &str,
        name: Option<String>,
        span: Span,
        node: Option<&syn::ItemImpl>,
    ) -> Result<(), String> {
        self.ancestors.push(TypedAncestor {
            kind: kind.into(),
            name,
            evidence: self.source.evidence(span)?,
            impl_context: node.map(|n| implementation(&self.source, n)).transpose()?,
        });
        Ok(())
    }
    pub(super) fn leave(&mut self) {
        self.ancestors.pop();
    }
    pub(super) fn anchor(
        &mut self,
        kind: &super::model::AnchorKind,
        name: &str,
        span: Span,
    ) -> Result<(), String> {
        let ancestors = self.legacy_ancestors();
        /* WHY: v1 AncestorKindとの互換性を保ちながらenumの完全syntaxを失わないよう、typed sidecarに保持する。 */
        let owners = owner_paths(&ancestors)?;
        let syntax = self.source.evidence(span)?;
        self.facts.push(TypedAnchor {
            relation: "reference_candidate".into(),
            kind: typed_anchor_kind(kind).into(),
            name: name.into(),
            node_sha256: syntax.sha256.clone(),
            excerpt_sha256: syntax.sha256.clone(),
            syntax,
            ancestors: self.ancestors.clone(),
            owner_paths: owners,
            impl_context: self
                .ancestors
                .iter()
                .rev()
                .find_map(|a| a.impl_context.clone()),
        });
        Ok(())
    }

    fn legacy_ancestors(&self) -> Vec<Ancestor> {
        self.ancestors
            .iter()
            .map(|ancestor| Ancestor {
                kind: legacy_ancestor_kind(&ancestor.kind),
                name: ancestor.name.clone(),
                evidence: ancestor.evidence.clone(),
                impl_context: ancestor.impl_context.clone(),
            })
            .collect()
    }
}

fn legacy_ancestor_kind(kind: &str) -> AncestorKind {
    match kind {
        "module" => AncestorKind::Module,
        "trait" => AncestorKind::Trait,
        "implementation" => AncestorKind::Implementation,
        "block" => AncestorKind::Block,
        _ => AncestorKind::Function,
    }
}

fn typed_anchor_kind(kind: &super::model::AnchorKind) -> &'static str {
    match kind {
        super::model::AnchorKind::EnumVariant => "enum_variant",
        super::model::AnchorKind::FunctionDeclaration => "function_declaration",
        super::model::AnchorKind::TestDeclaration => "test_declaration",
        super::model::AnchorKind::StructConstruction => "struct_construction",
    }
}

pub(in crate::source_closure) fn collect(source: &str) -> Result<Vec<TypedAnchor>, String> {
    let syntax = syn::parse_file(source).map_err(|error| error.to_string())?;
    super::scan::scan_file_with_typed_context(source, &syntax).map(|(_, facts)| facts)
}

pub(super) fn item_context(item: &syn::Item) -> (&'static str, Option<String>) {
    match item {
        syn::Item::Enum(n) => ("enum", Some(n.ident.to_string())),
        syn::Item::Fn(n) => ("function", Some(n.sig.ident.to_string())),
        syn::Item::Impl(_) => ("implementation", None),
        syn::Item::Trait(n) => ("trait", Some(n.ident.to_string())),
        syn::Item::Mod(n) => ("module", Some(n.ident.to_string())),
        _ => ("item", None),
    }
}

pub(super) fn item_span(item: &syn::Item) -> Span {
    item.span()
}
