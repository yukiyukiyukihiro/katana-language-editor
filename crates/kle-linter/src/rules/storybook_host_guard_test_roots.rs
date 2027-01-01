use std::collections::{HashMap, HashSet};
use syn::ext::IdentExt;
use syn::visit::Visit;

#[derive(Default)]
pub(super) struct Origins {
    imports: HashMap<String, Vec<String>>,
    shadows: HashSet<String>,
}

impl Origins {
    pub(super) fn from_file(file: &syn::File) -> Self {
        let mut origins = Self::default();
        for item in &file.items {
            if let syn::Item::Use(item) = item {
                origins.collect(&item.tree, &mut Vec::new());
            }
        }
        origins.visit_file(file);
        origins
    }

    pub(super) fn resolve(&self, path: &syn::Path) -> Option<Vec<String>> {
        let mut names = path
            .segments
            .iter()
            .map(|part| part.ident.unraw().to_string())
            .collect::<Vec<_>>();
        let first = names.first()?;
        if self.shadows.contains(first) {
            return None;
        }
        if let Some(source) = self.imports.get(first) {
            let mut resolved = source.clone();
            resolved.extend(names.drain(1..));
            if resolved
                .first()
                .is_some_and(|name| self.shadows.contains(name))
            {
                return None;
            }
            return Some(resolved);
        }
        Some(names)
    }

    pub(super) fn is_type(&self, ty: &syn::Type, canonical: &[&str]) -> bool {
        match ty {
            syn::Type::Reference(value) => self.is_type(&value.elem, canonical),
            syn::Type::Path(value) if value.qself.is_none() => {
                self.resolve(&value.path).is_some_and(|path| {
                    path.iter()
                        .map(String::as_str)
                        .eq(canonical.iter().copied())
                })
            }
            _ => false,
        }
    }

    pub(super) fn reserved_macro(&self, name: &str) -> bool {
        self.imports.contains_key(name)
            || self.shadows.contains(name)
            || self.imports.contains_key("std")
            || self.shadows.contains("std")
    }

    pub(super) fn defines_name(&self, name: &str) -> bool {
        self.imports.contains_key(name) || self.shadows.contains(name)
    }

    fn record(&mut self, prefix: &[String], source: String, local: String) {
        let mut path = prefix.to_vec();
        path.push(source);
        if self.imports.insert(local.clone(), path).is_some() {
            self.shadows.insert(local);
        }
    }

    fn collect(&mut self, tree: &syn::UseTree, prefix: &mut Vec<String>) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.unraw().to_string());
                self.collect(&path.tree, prefix);
                prefix.pop();
            }
            syn::UseTree::Name(name) => self.record(
                prefix,
                name.ident.unraw().to_string(),
                name.ident.unraw().to_string(),
            ),
            syn::UseTree::Rename(name) => self.record(
                prefix,
                name.ident.unraw().to_string(),
                name.rename.unraw().to_string(),
            ),
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    self.collect(item, prefix);
                }
            }
            syn::UseTree::Glob(_) => {}
        }
    }
}

impl<'ast> Visit<'ast> for Origins {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        let ident = match item {
            syn::Item::Const(value) => Some(&value.ident),
            syn::Item::Enum(value) => Some(&value.ident),
            syn::Item::Fn(value) => Some(&value.sig.ident),
            syn::Item::Mod(value) => Some(&value.ident),
            syn::Item::Static(value) => Some(&value.ident),
            syn::Item::Struct(value) => Some(&value.ident),
            syn::Item::Trait(value) => Some(&value.ident),
            syn::Item::Type(value) => Some(&value.ident),
            syn::Item::Union(value) => Some(&value.ident),
            _ => None,
        };
        if let Some(ident) = ident {
            self.shadows.insert(ident.unraw().to_string());
        }
        syn::visit::visit_item(self, item);
    }

    fn visit_generic_param(&mut self, param: &'ast syn::GenericParam) {
        let ident = match param {
            syn::GenericParam::Type(value) => Some(&value.ident),
            syn::GenericParam::Const(value) => Some(&value.ident),
            syn::GenericParam::Lifetime(_) => None,
        };
        if let Some(ident) = ident {
            self.shadows.insert(ident.unraw().to_string());
        }
        syn::visit::visit_generic_param(self, param);
    }
}
