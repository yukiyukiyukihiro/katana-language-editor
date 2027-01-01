use syn::{spanned::Spanned, visit::Visit};

use super::declaration_context::{implementation, owner_paths, unresolved_declarations};
use super::model::{Ancestor, AncestorKind, Candidate, DeclarationKind};
use super::source_text::SourceText;

pub(super) fn collect(
    path: &str,
    source: &str,
    file_sha256: &str,
) -> Result<Vec<Candidate>, String> {
    let syntax =
        syn::parse_file(source).map_err(|error| format!("cannot parse {path}: {error}"))?;
    let mut visitor = DeclarationVisitor {
        path,
        source: SourceText::new(source, &syntax)?,
        file_sha256,
        ancestors: Vec::new(),
        candidates: Vec::new(),
        error: None,
    };
    visitor.visit_file(&syntax);
    match visitor.error {
        Some(error) => Err(error),
        None => Ok(visitor.candidates),
    }
}

struct DeclarationVisitor<'a> {
    path: &'a str,
    source: SourceText<'a>,
    file_sha256: &'a str,
    ancestors: Vec<Ancestor>,
    candidates: Vec<Candidate>,
    error: Option<String>,
}

impl DeclarationVisitor<'_> {
    fn add(&mut self, name: &syn::Ident, kind: DeclarationKind, span: proc_macro2::Span) {
        let result = candidate(self, name, kind, span);
        match result {
            Ok(candidate) => self.candidates.push(candidate),
            Err(error) => self.error = Some(error),
        }
    }

    fn within(
        &mut self,
        kind: AncestorKind,
        name: Option<String>,
        span: proc_macro2::Span,
        visit: impl FnOnce(&mut Self),
    ) {
        match self.source.evidence(span) {
            Ok(evidence) => {
                self.ancestors.push(Ancestor {
                    kind,
                    name,
                    evidence,
                    impl_context: None,
                });
                visit(self);
                self.ancestors.pop();
            }
            Err(error) => self.error = Some(error),
        }
    }
}

fn candidate(
    visitor: &DeclarationVisitor<'_>,
    name: &syn::Ident,
    kind: DeclarationKind,
    span: proc_macro2::Span,
) -> Result<Candidate, String> {
    let node = visitor.source.evidence(span)?;
    let impl_context = visitor
        .ancestors
        .iter()
        .rev()
        .find_map(|ancestor| ancestor.impl_context.clone());
    let unresolved = unresolved_declarations(impl_context.as_ref());
    Ok(Candidate {
        path: visitor.path.into(),
        file_sha256: visitor.file_sha256.into(),
        name: name.to_string(),
        kind,
        owner_paths: owner_paths(&visitor.ancestors)?,
        ancestors: visitor.ancestors.clone(),
        impl_context,
        span: node.span,
        node_sha256: node.sha256,
        raw: node.raw,
        unresolved,
    })
}

impl<'ast> Visit<'ast> for DeclarationVisitor<'_> {
    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.add(&node.ident, DeclarationKind::StructDeclaration, node.span());
        syn::visit::visit_item_struct(self, node);
    }
    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.within(
            AncestorKind::Enum,
            Some(node.ident.to_string()),
            node.span(),
            |this| {
                for variant in &node.variants {
                    this.add(&variant.ident, DeclarationKind::EnumVariant, variant.span());
                    syn::visit::visit_variant(this, variant);
                }
            },
        );
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        let kind = if node
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident("test"))
        {
            DeclarationKind::TestDeclaration
        } else {
            DeclarationKind::FreeFunction
        };
        self.add(&node.sig.ident, kind, node.span());
        self.within(
            AncestorKind::Function,
            Some(node.sig.ident.to_string()),
            node.span(),
            |this| syn::visit::visit_item_fn(this, node),
        );
    }

    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        self.within(
            AncestorKind::Trait,
            Some(node.ident.to_string()),
            node.span(),
            |this| syn::visit::visit_item_trait(this, node),
        );
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        self.add(&node.sig.ident, DeclarationKind::TraitMethod, node.span());
        self.within(
            AncestorKind::Function,
            Some(node.sig.ident.to_string()),
            node.span(),
            |this| syn::visit::visit_trait_item_fn(this, node),
        );
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        match implementation(&self.source, node) {
            Ok(context) => {
                self.ancestors.push(Ancestor {
                    kind: AncestorKind::Implementation,
                    name: None,
                    evidence: context.evidence.clone(),
                    impl_context: Some(context),
                });
                syn::visit::visit_item_impl(self, node);
                self.ancestors.pop();
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.add(&node.sig.ident, DeclarationKind::ImplMethod, node.span());
        self.within(
            AncestorKind::Function,
            Some(node.sig.ident.to_string()),
            node.span(),
            |this| syn::visit::visit_impl_item_fn(this, node),
        );
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        self.within(
            AncestorKind::Module,
            Some(node.ident.to_string()),
            node.span(),
            |this| syn::visit::visit_item_mod(this, node),
        );
    }

    fn visit_block(&mut self, node: &'ast syn::Block) {
        self.within(AncestorKind::Block, None, node.span(), |this| {
            syn::visit::visit_block(this, node)
        });
    }
}
