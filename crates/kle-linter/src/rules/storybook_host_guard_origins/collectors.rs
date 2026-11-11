use super::{DTO, PREFIX, ROOT, UI_STATE_DTO, UI_STATE_PATH};
use std::collections::{HashMap, HashSet};
use syn::ext::IdentExt;
use syn::visit::Visit;

pub(super) struct CollectedOrigins {
    pub(super) aliases: HashSet<String>,
    pub(super) shadows: HashSet<String>,
    pub(super) ambiguous: bool,
}

pub(super) fn collect(file: &syn::File) -> CollectedOrigins {
    let mut imports = ImportCollector::default();
    for item in &file.items {
        if let syn::Item::Use(item) = item {
            imports.uncertain |= !matches!(item.vis, syn::Visibility::Inherited);
            imports.walk(&item.tree, &mut Vec::new());
        }
    }
    let mut shadows = ShadowCollector::default();
    shadows.visit_file(file);
    for (name, count) in &shadows.imports {
        if !imports.aliases.contains(name) || *count != 1 {
            shadows.names.insert(name.clone());
        }
    }
    CollectedOrigins {
        aliases: imports.aliases,
        shadows: shadows.names,
        ambiguous: shadows.glob || imports.uncertain,
    }
}

#[derive(Default)]
struct ImportCollector {
    aliases: HashSet<String>,
    uncertain: bool,
}

impl ImportCollector {
    fn record(&mut self, prefix: &[String], source: &str, local: &str) {
        let text = prefix.iter().map(String::as_str).eq(PREFIX.iter().copied()) && source == DTO;
        let state = prefix
            .iter()
            .map(String::as_str)
            .eq(UI_STATE_PATH.iter().copied().take(2))
            && source == UI_STATE_DTO;
        if text || state {
            self.aliases.insert(local.to_owned());
        } else if prefix.first().is_some_and(|part| part == ROOT) && source == DTO {
            self.uncertain = true;
            self.aliases.insert(local.to_owned());
        }
    }

    fn walk(&mut self, tree: &syn::UseTree, prefix: &mut Vec<String>) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.unraw().to_string());
                self.walk(&path.tree, prefix);
                prefix.pop();
            }
            syn::UseTree::Name(name) => {
                let source = name.ident.unraw().to_string();
                self.record(prefix, &source, &source);
            }
            syn::UseTree::Rename(rename) => {
                let local = rename.rename.unraw().to_string();
                self.record(prefix, &rename.ident.unraw().to_string(), &local);
            }
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    self.walk(item, prefix);
                }
            }
            syn::UseTree::Glob(_) => {}
        }
    }
}

#[derive(Default)]
struct ShadowCollector {
    names: HashSet<String>,
    imports: HashMap<String, usize>,
    glob: bool,
}

impl ShadowCollector {
    fn add(&mut self, ident: &syn::Ident) {
        self.names.insert(ident.unraw().to_string());
    }

    fn generic(&mut self, param: &syn::GenericParam) {
        match param {
            syn::GenericParam::Type(p) => self.add(&p.ident),
            syn::GenericParam::Const(p) => self.add(&p.ident),
            syn::GenericParam::Lifetime(_) => {}
        }
    }
}

impl<'ast> Visit<'ast> for ShadowCollector {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        let ident = match item {
            syn::Item::Const(value) => Some(&value.ident),
            syn::Item::ExternCrate(value) => Some(
                value
                    .rename
                    .as_ref()
                    .map_or(&value.ident, |(_, ident)| ident),
            ),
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
            self.add(ident);
        }
        syn::visit::visit_item(self, item);
    }

    fn visit_generic_param(&mut self, param: &'ast syn::GenericParam) {
        self.generic(param);
        syn::visit::visit_generic_param(self, param);
    }

    fn visit_pat_ident(&mut self, pat: &'ast syn::PatIdent) {
        self.add(&pat.ident);
        syn::visit::visit_pat_ident(self, pat);
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        syn::visit::visit_item_use(self, item);
    }

    fn visit_use_tree(&mut self, tree: &'ast syn::UseTree) {
        match tree {
            syn::UseTree::Name(name) => {
                *self
                    .imports
                    .entry(name.ident.unraw().to_string())
                    .or_default() += 1
            }
            syn::UseTree::Rename(rename) => {
                *self
                    .imports
                    .entry(rename.rename.unraw().to_string())
                    .or_default() += 1
            }
            syn::UseTree::Glob(_) => self.glob = true,
            _ => {}
        }
        syn::visit::visit_use_tree(self, tree);
    }
}
