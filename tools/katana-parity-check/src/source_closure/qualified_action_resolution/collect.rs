use std::collections::BTreeSet;
use std::path::{Component, Path};

use super::scope::key;
use super::{Candidate, MAX_PATH_DEPTH, Resolver, Scope, imports, unconditional};

impl Resolver<'_> {
    pub(super) fn collect(
        &self,
        scope: &Scope,
        path: &[&str],
        out: &mut Vec<Candidate>,
        includes: &mut BTreeSet<String>,
    ) -> Option<()> {
        if includes.len() >= MAX_PATH_DEPTH || !includes.insert(scope.file.clone()) {
            return None;
        }
        let has_include = scope.items.iter().any(
            |item| matches!(item, syn::Item::Macro(node) if node.mac.path.is_ident("include")),
        );
        for item in &scope.items {
            self.collect_item(scope, path, item, has_include, out, includes)?;
        }
        includes.remove(&scope.file);
        Some(())
    }

    fn collect_item(
        &self,
        scope: &Scope,
        path: &[&str],
        item: &syn::Item,
        has_include: bool,
        out: &mut Vec<Candidate>,
        includes: &mut BTreeSet<String>,
    ) -> Option<()> {
        match item {
            syn::Item::Mod(module) if module.ident == path[0] => {
                if path.len() < 2 || !unconditional(&module.attrs) {
                    return None;
                }
                out.push(Candidate::Module(self.module_scope(scope, module)?));
            }
            syn::Item::Enum(item) if item.ident == path[0] => {
                validate_action_enum(item, path)?;
                out.push(Candidate::File(scope.file.clone()));
            }
            syn::Item::Use(item) => collect_import(item, path[0], has_include, out)?,
            syn::Item::Macro(item) if item.mac.path.is_ident("include") => {
                let included = self.included_scope(scope, item)?;
                self.collect(&included, path, out, includes)?;
            }
            _ if blocks_candidate(item, path[0]) => return None,
            _ => {}
        }
        Some(())
    }

    fn included_scope(&self, scope: &Scope, item: &syn::ItemMacro) -> Option<Scope> {
        if !unconditional(&item.attrs) {
            return None;
        }
        let literal: syn::LitStr = syn::parse2(item.mac.tokens.clone()).ok()?;
        let name = literal.value();
        if name.contains('\\') || name.contains('/') {
            return None;
        }
        let mut parts = Path::new(&name).components();
        if !matches!(parts.next(), Some(Component::Normal(_))) || parts.next().is_some() {
            return None;
        }
        let file = Path::new(&scope.file).parent()?.join(name);
        self.file_scope(&key(&file)?, scope.directory.clone())
    }

    fn module_scope(&self, scope: &Scope, module: &syn::ItemMod) -> Option<Scope> {
        let directory = scope.directory.join(module.ident.to_string());
        if let Some((_, items)) = &module.content {
            return Some(Scope {
                file: scope.file.clone(),
                directory,
                items: items.clone(),
            });
        }
        let direct = key(&scope.directory.join(format!("{}.rs", module.ident)))?;
        let nested = key(&directory.join("mod.rs"))?;
        match (
            self.sources.contains_key(&direct),
            self.sources.contains_key(&nested),
        ) {
            (true, false) => self.file_scope(&direct, directory),
            (false, true) => self.file_scope(&nested, directory),
            _ => None,
        }
    }
}

fn validate_action_enum(item: &syn::ItemEnum, path: &[&str]) -> Option<()> {
    if path.len() != 2
        || !unconditional(&item.attrs)
        || !matches!(item.vis, syn::Visibility::Public(_))
    {
        return None;
    }
    let variants: Vec<_> = item
        .variants
        .iter()
        .filter(|variant| variant.ident == path[1])
        .collect();
    let [variant] = variants.as_slice() else {
        return None;
    };
    unconditional(&variant.attrs).then_some(())
}

fn blocks_candidate(item: &syn::Item, name: &str) -> bool {
    match item {
        syn::Item::Macro(_) => true,
        syn::Item::Struct(item) => item.ident == name,
        syn::Item::Union(item) => item.ident == name,
        syn::Item::Type(item) => item.ident == name,
        syn::Item::Trait(item) => item.ident == name,
        syn::Item::ExternCrate(item) => {
            item.rename.as_ref().map_or(&item.ident, |(_, name)| name) == name
        }
        _ => false,
    }
}

fn collect_import(
    item: &syn::ItemUse,
    wanted: &str,
    has_include: bool,
    out: &mut Vec<Candidate>,
) -> Option<()> {
    if has_include && imports::has_glob(&item.tree) {
        return None;
    }
    let mut names = Vec::new();
    imports::collect(&item.tree, Vec::new(), &mut names)?;
    for (name, target) in names {
        if name == "include" {
            return None;
        }
        if name != wanted {
            continue;
        }
        if !matches!(item.vis, syn::Visibility::Public(_))
            || !unconditional(&item.attrs)
            || item.leading_colon.is_some()
        {
            return None;
        }
        out.push(Candidate::Import(target));
    }
    Some(())
}
