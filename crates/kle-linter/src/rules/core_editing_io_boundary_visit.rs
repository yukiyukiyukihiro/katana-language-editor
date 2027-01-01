use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::Visit;

use super::io_boundary;
use super::markdown_metadata;
use super::{Visitor, is_forbidden_identifier, is_ui_dependency};

impl<'ast> Visit<'ast> for Visitor {
    fn visit_file(&mut self, node: &'ast syn::File) {
        self.std_aliases.push_items(&node.items);
        syn::visit::visit_file(self, node);
        self.std_aliases.pop();
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        if let Some((_, items)) = &node.content {
            for attribute in &node.attrs {
                self.visit_attribute(attribute);
            }
            self.visit_visibility(&node.vis);
            self.visit_ident(&node.ident);
            self.std_aliases.push_items(items);
            for item in items {
                self.visit_item(item);
            }
            self.std_aliases.pop();
        } else {
            syn::visit::visit_item_mod(self, node);
        }
    }

    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        if io_boundary::has_forbidden_io_use(&node.tree, &[], &self.std_aliases) {
            self.reject(node.tree.span(), "std filesystem, process, or network I/O");
        }
        syn::visit::visit_item_use(self, node);
    }

    fn visit_use_tree(&mut self, node: &'ast syn::UseTree) {
        if io_boundary::has_backend_use(node) {
            self.reject(node.span(), "OS clipboard or dialog backend dependency");
        }
        match node {
            syn::UseTree::Path(path)
                if self.semantic && is_ui_dependency(&path.ident.unraw().to_string()) =>
            {
                self.reject(path.ident.span(), &path.ident.unraw().to_string());
            }
            syn::UseTree::Name(name)
                if self.semantic && is_ui_dependency(&name.ident.unraw().to_string()) =>
            {
                self.reject(name.ident.span(), &name.ident.unraw().to_string());
            }
            syn::UseTree::Rename(rename)
                if self.semantic && is_ui_dependency(&rename.ident.unraw().to_string()) =>
            {
                self.reject(rename.ident.span(), &rename.ident.unraw().to_string());
            }
            _ => {}
        }
        syn::visit::visit_use_tree(self, node);
    }

    fn visit_path(&mut self, node: &'ast syn::Path) {
        for segment in &node.segments {
            let name = segment.ident.unraw().to_string();
            if (self.semantic && is_ui_dependency(&name))
                || io_boundary::is_backend_dependency(&name)
            {
                self.reject(segment.ident.span(), &segment.ident.unraw().to_string());
            }
        }
        if io_boundary::has_forbidden_io_path(node, &self.std_aliases) {
            self.reject(node.span(), "std filesystem, process, or network I/O");
        }
        if markdown_metadata::is_canonical_formatter_path(node) {
            /* WHY: 絶対外部crateのMarkdown整形metadataをUI layoutと混同しない。 */
            for segment in node.segments.iter().take(2) {
                self.visit_path_segment(segment);
            }
        } else {
            syn::visit::visit_path(self, node);
        }
    }

    fn visit_item_extern_crate(&mut self, node: &'ast syn::ItemExternCrate) {
        if markdown_metadata::is_forged_root_binding(node) {
            self.reject(node.span(), "forged katana_markdown_linter crate root");
        }
        syn::visit::visit_item_extern_crate(self, node);
    }

    fn visit_ident(&mut self, node: &'ast syn::Ident) {
        let name = node.unraw().to_string();
        if self.semantic && (is_ui_dependency(&name) || is_forbidden_identifier(&name)) {
            self.reject(node.span(), &name);
        }
        syn::visit::visit_ident(self, node);
    }
}
