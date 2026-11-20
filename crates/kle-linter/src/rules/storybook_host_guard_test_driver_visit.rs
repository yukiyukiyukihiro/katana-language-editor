use super::{TestDriverVisitor, patterns, policy};
use syn::ext::IdentExt;
use syn::visit::Visit;

impl<'ast> Visit<'ast> for TestDriverVisitor {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        if self.function_depth > 0 || matches!(item, syn::Item::Verbatim(_)) {
            use syn::spanned::Spanned;
            self.reject(
                &syn::Ident::new("item", item.span()),
                "nested items are ambiguous",
            );
        }
        syn::visit::visit_item(self, item);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.check_path(path);
        syn::visit::visit_path(self, path);
    }

    fn visit_expr_path(&mut self, value: &'ast syn::ExprPath) {
        if value.qself.is_none()
            && value.attrs.is_empty()
            && value
                .path
                .get_ident()
                .is_some_and(|name| self.scope.binds(&name.unraw().to_string()))
        {
            return;
        }
        syn::visit::visit_expr_path(self, value);
    }

    fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
        if self
            .unit_enum_derives
            .contains(&super::derives::span_key(attr))
        {
            return;
        }
        if let Some(ident) = attr.path().get_ident() {
            let name = ident.unraw().to_string();
            if matches!(name.as_str(), "cfg" | "test" | "path")
                && !self.origins.reserved_macro(&name)
            {
                return;
            }
        }
        if let Some(first) = attr.path().segments.first() {
            self.reject(&first.ident, "opaque attribute is outside driver grammar");
        }
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        for attribute in &item.attrs {
            self.visit_attribute(attribute);
        }
        if self.function_depth > 0 {
            self.reject(
                &syn::Ident::new("use", item.use_token.span),
                "nested imports are ambiguous",
            );
        }
        self.check_use_tree(&item.tree, &mut Vec::new());
    }

    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        self.reject(&item.ident, "extern crate aliases are not driver grammar");
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        let outer = self.enter_function(&item.sig, &item.block);
        syn::visit::visit_item_fn(self, item);
        self.scope = outer;
        self.function_depth -= 1;
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        let outer = self.enter_function(&item.sig, &item.block);
        syn::visit::visit_impl_item_fn(self, item);
        self.scope = outer;
        self.function_depth -= 1;
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if item.content.is_some() {
            self.reject(&item.ident, "inline module scopes are not driver grammar");
        }
        syn::visit::visit_item_mod(self, item);
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        self.check_type_definition(&item.ident);
        syn::visit::visit_item_struct(self, item);
    }

    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        self.check_type_definition(&item.ident);
        syn::visit::visit_item_enum(self, item);
    }

    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        self.check_type_definition(&item.ident);
        syn::visit::visit_item_type(self, item);
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        self.check_type_definition(&item.ident);
        syn::visit::visit_item_trait(self, item);
    }

    fn visit_item_union(&mut self, item: &'ast syn::ItemUnion) {
        self.check_type_definition(&item.ident);
        syn::visit::visit_item_union(self, item);
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if let Some(ident) = &item.ident {
            self.reject(ident, "macro definitions are opaque");
        } else {
            self.scan_macro(&item.mac);
        }
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.scan_macro(mac);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let method = call.method.unraw().to_string();
        let location = crate::span::SpanOps::start(call.method.span());
        let canonical = self.scope.canonical_run == Some((location.line, location.column));
        if method == "run_ui" && (canonical || self.is_run_ui(call)) {
            self.visit_expr(&call.receiver);
            if let Some(input) = call.args.first() {
                self.visit_expr(input);
            }
            return;
        }
        let ax_label = method == "label"
            && call.args.is_empty()
            && self.scope.is_node(&call.receiver, &self.origins);
        if matches!(
            method.as_str(),
            "show" | "run_ui" | "show_current_unforwarded" | "show_with_closed_frame"
        ) || (policy::widget_method(&method) && !ax_label)
            || patterns::is_renderer_definition(&method)
        {
            self.reject(&call.method, "widget or unknown UI path is forbidden");
        }
        let initial = self.scope.nodes.len();
        if let Some(node) = self.ax_closure_node(call) {
            self.scope.nodes.push(node);
        }
        syn::visit::visit_expr_method_call(self, call);
        self.scope.nodes.truncate(initial);
    }
}

impl TestDriverVisitor {
    fn check_use_tree(&mut self, tree: &syn::UseTree, prefix: &mut Vec<syn::Ident>) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.clone());
                self.check_use_tree(&path.tree, prefix);
                prefix.pop();
            }
            syn::UseTree::Name(name) => self.check_import(prefix, &name.ident),
            syn::UseTree::Rename(name) => self.check_import(prefix, &name.ident),
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    self.check_use_tree(item, prefix);
                }
            }
            syn::UseTree::Glob(star) => {
                self.reject(
                    &syn::Ident::new("glob", star.star_token.span),
                    "glob import is ambiguous",
                );
            }
        }
    }

    fn check_import(&mut self, prefix: &[syn::Ident], ident: &syn::Ident) {
        let segments = prefix
            .iter()
            .cloned()
            .chain([ident.clone()])
            .map(|ident| syn::PathSegment {
                ident,
                arguments: syn::PathArguments::None,
            })
            .collect();
        self.check_path(&syn::Path {
            leading_colon: None,
            segments,
        });
    }
}
