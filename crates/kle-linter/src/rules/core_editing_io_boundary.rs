use std::collections::HashMap;
use syn::ext::IdentExt;

pub(super) fn is_backend_dependency(name: &str) -> bool {
    matches!(
        name,
        "arboard"
            | "rfd"
            | "clipboard_rs"
            | "clipboard_rs_core"
            | "native_dialog"
            | "native_dialog_derive"
            | "copypasta"
            | "wl_clipboard_rs"
            | "x11_clipboard"
            | "tinyfiledialogs"
    )
}

pub(super) fn has_backend_use(tree: &syn::UseTree) -> bool {
    match tree {
        syn::UseTree::Path(path) => {
            is_backend_dependency(&path.ident.unraw().to_string()) || has_backend_use(&path.tree)
        }
        syn::UseTree::Name(name) => is_backend_dependency(&name.ident.unraw().to_string()),
        syn::UseTree::Rename(rename) => is_backend_dependency(&rename.ident.unraw().to_string()),
        syn::UseTree::Group(group) => group.items.iter().any(has_backend_use),
        syn::UseTree::Glob(_) => false,
    }
}

#[derive(Default)]
pub(super) struct StdAliasScopes {
    scopes: Vec<HashMap<String, Vec<String>>>,
}

impl StdAliasScopes {
    pub(super) fn push_items(&mut self, items: &[syn::Item]) {
        let mut aliases = HashMap::new();
        for item in items {
            if let syn::Item::Use(item_use) = item {
                collect_std_aliases(&item_use.tree, &[], &mut aliases);
            }
        }
        self.scopes.push(aliases);
    }

    pub(super) fn pop(&mut self) {
        self.scopes.pop();
    }

    fn resolve(&self, segments: &[String]) -> Vec<String> {
        let Some(alias) = segments.first() else {
            return Vec::new();
        };
        let Some(target) = self.scopes.iter().rev().find_map(|scope| scope.get(alias)) else {
            return segments.to_vec();
        };
        target
            .iter()
            .cloned()
            .chain(segments[1..].iter().cloned())
            .collect()
    }
}

pub(super) fn has_forbidden_io_path(path: &syn::Path, aliases: &StdAliasScopes) -> bool {
    let segments = path
        .segments
        .iter()
        .map(|segment| segment.ident.unraw().to_string())
        .collect::<Vec<_>>();
    is_forbidden_io_segments(&aliases.resolve(&segments))
}

pub(super) fn has_forbidden_io_use(
    tree: &syn::UseTree,
    prefix: &[String],
    aliases: &StdAliasScopes,
) -> bool {
    match tree {
        syn::UseTree::Path(path) => {
            let mut next = prefix.to_vec();
            next.push(path.ident.unraw().to_string());
            is_forbidden_io_segments(&aliases.resolve(&next))
                || has_forbidden_io_use(&path.tree, &next, aliases)
        }
        syn::UseTree::Name(name) => {
            let mut full = prefix.to_vec();
            full.push(name.ident.unraw().to_string());
            is_forbidden_io_segments(&aliases.resolve(&full))
        }
        syn::UseTree::Rename(rename) => {
            let mut full = prefix.to_vec();
            full.push(rename.ident.unraw().to_string());
            is_forbidden_io_segments(&aliases.resolve(&full))
        }
        syn::UseTree::Group(group) => group
            .items
            .iter()
            .any(|item| has_forbidden_io_use(item, prefix, aliases)),
        syn::UseTree::Glob(_) => is_forbidden_io_segments(&aliases.resolve(prefix)),
    }
}

fn collect_std_aliases(
    tree: &syn::UseTree,
    prefix: &[String],
    aliases: &mut HashMap<String, Vec<String>>,
) {
    match tree {
        syn::UseTree::Path(path) => {
            let mut next = prefix.to_vec();
            next.push(path.ident.unraw().to_string());
            collect_std_aliases(&path.tree, &next, aliases);
        }
        syn::UseTree::Rename(rename) => collect_rename_alias(rename, prefix, aliases),
        syn::UseTree::Group(group) => {
            for item in &group.items {
                collect_std_aliases(item, prefix, aliases);
            }
        }
        syn::UseTree::Name(_) | syn::UseTree::Glob(_) => {}
    }
}

fn collect_rename_alias(
    rename: &syn::UseRename,
    prefix: &[String],
    aliases: &mut HashMap<String, Vec<String>>,
) {
    let name = rename.ident.unraw().to_string();
    let mut source = prefix.to_vec();
    if name != "self" {
        source.push(name);
    }
    if source.first().is_some_and(|root| root == "std") {
        aliases.insert(rename.rename.unraw().to_string(), source);
    }
}

fn is_forbidden_io_segments(segments: &[String]) -> bool {
    segments.first().is_some_and(|root| root == "std")
        && segments
            .get(1)
            .is_some_and(|module| matches!(module.as_str(), "fs" | "process" | "net"))
}
