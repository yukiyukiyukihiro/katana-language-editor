use syn::{Item, Macro, spanned::Spanned, visit::Visit};

use super::AnchorScanner;
use crate::source_closure::ast_scan::{VecMacroInput, macro_recovery};
use crate::source_closure::source_anchor::model::AnchorKind;
use crate::source_closure::source_anchor::spans::make_unresolved;

impl<'ast> Visit<'ast> for AnchorScanner<'_> {
    fn visit_item(&mut self, item: &'ast Item) {
        if enter_typed_item(self, item).is_err() {
            return;
        }
        visit_item_contents(self, item);
        leave_typed_item(self);
    }

    fn visit_expr_struct(&mut self, node: &'ast syn::ExprStruct) {
        let name = node
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>()
            .join("::");
        self.push_anchor(AnchorKind::StructConstruction, name, node.span());
        syn::visit::visit_expr_struct(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        let name = node.sig.ident.to_string();
        let kind = if node.attrs.iter().any(|attr| {
            attr.path()
                .segments
                .last()
                .is_some_and(|part| part.ident == "test")
        }) {
            AnchorKind::TestDeclaration
        } else {
            AnchorKind::FunctionDeclaration
        };
        self.push_anchor(kind, name.clone(), node.span());
        if let Some(typed) = &mut self.typed
            && let Err(error) = typed.enter("function", Some(name.clone()), node.span(), None)
        {
            self.span_error = Some(error);
            return;
        }
        self.with_owner(name, |this| syn::visit::visit_impl_item_fn(this, node));
        if let Some(typed) = &mut self.typed {
            typed.leave();
        }
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        let name = node.sig.ident.to_string();
        self.push_anchor(AnchorKind::FunctionDeclaration, name.clone(), node.span());
        if let Some(typed) = &mut self.typed
            && let Err(error) = typed.enter("function", Some(name.clone()), node.span(), None)
        {
            self.span_error = Some(error);
            return;
        }
        self.with_owner(name, |this| syn::visit::visit_trait_item_fn(this, node));
        if let Some(typed) = &mut self.typed {
            typed.leave();
        }
    }

    fn visit_block(&mut self, node: &'ast syn::Block) {
        if let Some(typed) = &mut self.typed
            && let Err(error) = typed.enter("block", None, node.span(), None)
        {
            self.span_error = Some(error);
            return;
        }
        syn::visit::visit_block(self, node);
        if let Some(typed) = &mut self.typed {
            typed.leave();
        }
    }

    fn visit_macro(&mut self, node: &'ast Macro) {
        let span = node.span();
        let result = macro_recovery::VecMacroInput::parse_macro(node, self.bare_vec_ambiguous);
        let reason = match result {
            Ok(VecMacroInput::List(items)) => {
                for item in items {
                    self.visit_expr(&item);
                }
                "vec macro tokens recovered as syntax only; expansion and callback behavior remain unresolved".to_owned()
            }
            Ok(VecMacroInput::Repeat { value, count }) => {
                self.visit_expr(&value);
                self.visit_expr(&count);
                "vec repeat tokens recovered once as syntax only; expansion and evaluation remain unresolved".to_owned()
            }
            Err(reason) => reason,
        };
        match make_unresolved(self.source, &self.owner, span, reason) {
            Ok(record) => self.unresolved.push(record),
            Err(error) => self.span_error = Some(error),
        }
    }
}

fn enter_typed_item(scanner: &mut AnchorScanner<'_>, item: &Item) -> Result<(), ()> {
    let Some(typed) = &mut scanner.typed else {
        return Ok(());
    };
    let (kind, name) = crate::source_closure::source_anchor::typed_context::item_context(item);
    let node = match item {
        Item::Impl(node) => Some(node),
        _ => None,
    };
    if let Err(error) = typed.enter(
        kind,
        name,
        crate::source_closure::source_anchor::typed_context::item_span(item),
        node,
    ) {
        scanner.span_error = Some(error);
        return Err(());
    }
    Ok(())
}

fn leave_typed_item(scanner: &mut AnchorScanner<'_>) {
    if let Some(typed) = &mut scanner.typed {
        typed.leave();
    }
}

fn visit_item_contents(scanner: &mut AnchorScanner<'_>, item: &Item) {
    match item {
        Item::Enum(node) => visit_enum(scanner, node),
        Item::Fn(node) => visit_function(scanner, node),
        Item::Impl(node) => scanner.scan_impl(node),
        Item::Trait(node) => scanner.with_owner(node.ident.to_string(), |this| {
            syn::visit::visit_item_trait(this, node)
        }),
        Item::Mod(node) => scanner.with_owner(node.ident.to_string(), |this| {
            syn::visit::visit_item_mod(this, node)
        }),
        _ => syn::visit::visit_item(scanner, item),
    }
}

fn visit_enum(scanner: &mut AnchorScanner<'_>, node: &syn::ItemEnum) {
    scanner.with_owner(node.ident.to_string(), |this| {
        for variant in &node.variants {
            this.push_anchor(
                AnchorKind::EnumVariant,
                variant.ident.to_string(),
                variant.span(),
            );
            syn::visit::visit_variant(this, variant);
        }
    });
}

fn visit_function(scanner: &mut AnchorScanner<'_>, node: &syn::ItemFn) {
    let name = node.sig.ident.to_string();
    let kind = if node.attrs.iter().any(|attr| {
        attr.path()
            .segments
            .last()
            .is_some_and(|part| part.ident == "test")
    }) {
        AnchorKind::TestDeclaration
    } else {
        AnchorKind::FunctionDeclaration
    };
    scanner.push_anchor(kind, name.clone(), node.span());
    scanner.with_owner(name, |this| syn::visit::visit_item_fn(this, node));
}
