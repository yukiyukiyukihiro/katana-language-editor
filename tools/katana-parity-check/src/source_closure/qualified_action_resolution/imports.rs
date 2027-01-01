use syn::UseTree;

pub(super) fn collect(
    tree: &UseTree,
    mut prefix: Vec<String>,
    out: &mut Vec<(String, Vec<String>)>,
) -> Option<()> {
    match tree {
        UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            collect(&path.tree, prefix, out)
        }
        UseTree::Name(name) => append_import(prefix, &name.ident, None, out),
        UseTree::Rename(rename) => append_import(prefix, &rename.ident, Some(&rename.rename), out),
        UseTree::Group(group) => {
            for item in &group.items {
                collect(item, prefix.clone(), out)?;
            }
            Some(())
        }
        UseTree::Glob(_) => Some(()),
    }
}

fn append_import(
    mut source: Vec<String>,
    name: &syn::Ident,
    rename: Option<&syn::Ident>,
    out: &mut Vec<(String, Vec<String>)>,
) -> Option<()> {
    let name = name.to_string();
    if name == "self" || rename.is_some_and(|alias| alias == "_") {
        return None;
    }
    let local = rename.map_or_else(|| name.clone(), ToString::to_string);
    source.push(name);
    out.push((local, source));
    Some(())
}

pub(super) fn has_glob(tree: &UseTree) -> bool {
    match tree {
        UseTree::Glob(_) => true,
        UseTree::Path(path) => has_glob(&path.tree),
        UseTree::Group(group) => group.items.iter().any(has_glob),
        _ => false,
    }
}
