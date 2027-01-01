use std::collections::HashSet;
use syn::ext::IdentExt;
use syn::visit::Visit;

#[derive(Default)]
struct Collector {
    imports: Vec<(Vec<String>, String)>,
}

pub(super) fn kuc_egui_aliases(file: &syn::File) -> HashSet<String> {
    let mut collector = Collector::default();
    collector.visit_file(file);
    let mut aliases = HashSet::new();
    loop {
        let count = aliases.len();
        for (path, alias) in &collector.imports {
            if is_kuc_path(path, &aliases) {
                aliases.insert(alias.clone());
            }
        }
        if aliases.len() == count {
            return aliases;
        }
    }
}

fn is_kuc_path(path: &[String], aliases: &HashSet<String>) -> bool {
    (path.first().is_some_and(|part| part == "katana_ui_core")
        && path.get(1).is_some_and(|part| part == "egui"))
        || path.first().is_some_and(|part| aliases.contains(part))
}

impl<'ast> Visit<'ast> for Collector {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.collect(&item.tree, &mut Vec::new());
        syn::visit::visit_item_use(self, item);
    }
}

impl Collector {
    fn collect(&mut self, tree: &syn::UseTree, prefix: &mut Vec<String>) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.unraw().to_string());
                self.collect(&path.tree, prefix);
                prefix.pop();
            }
            syn::UseTree::Name(name) => {
                let name = name.ident.unraw().to_string();
                self.add_import(prefix, &name, &name);
            }
            syn::UseTree::Rename(rename) => self.add_import(
                prefix,
                &rename.ident.unraw().to_string(),
                &rename.rename.unraw().to_string(),
            ),
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    self.collect(item, prefix);
                }
            }
            syn::UseTree::Glob(_) => {}
        }
    }

    fn add_import(&mut self, prefix: &[String], name: &str, alias: &str) {
        let mut path = prefix.to_vec();
        if name != "self" {
            path.push(name.to_owned());
        }
        let alias = if alias == "self" {
            path.last().cloned().unwrap_or_else(|| alias.to_owned())
        } else {
            alias.to_owned()
        };
        self.imports.push((path, alias));
    }
}
