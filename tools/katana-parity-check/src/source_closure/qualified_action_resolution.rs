use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

mod collect;
mod imports;
mod scope;
#[cfg(test)]
mod tests;
use scope::{Scope, clean_path, unconditional};

const MAX_PATH_DEPTH: usize = 128;

struct Resolver<'a> {
    sources: &'a BTreeMap<String, syn::File>,
    root: String,
    visiting: BTreeSet<(String, String)>,
}

/// Returns the authenticated file containing the resolved enum variant.
pub(super) fn resolve(
    sources: &BTreeMap<String, syn::File>,
    root: &str,
    syntax_path: &str,
) -> Option<String> {
    let segments: Vec<_> = syntax_path.split("::").collect();
    if segments
        .iter()
        .enumerate()
        .any(|(i, s)| !(i == 0 && *s == "crate") && syn::parse_str::<syn::Ident>(s).is_err())
    {
        return None;
    }
    let segments = segments.strip_prefix(&["crate"]).unwrap_or(&segments);
    if segments.len() < 2 || clean_path(Path::new(root))?.to_str()? != root {
        return None;
    }
    let mut resolver = Resolver {
        sources,
        root: root.to_owned(),
        visiting: BTreeSet::new(),
    };
    let scope = resolver.file_scope(root, Path::new(root).parent()?.to_path_buf())?;
    resolver.walk(scope, segments)
}

impl Resolver<'_> {
    fn walk(&mut self, scope: Scope, path: &[&str]) -> Option<String> {
        if self.visiting.len() >= MAX_PATH_DEPTH || path.len() > MAX_PATH_DEPTH {
            return None;
        }
        let key = (
            format!("{}:{:?}", scope.file, scope.directory),
            path.join("::"),
        );
        if !self.visiting.insert(key.clone()) {
            return None;
        }
        let result = self.walk_inner(scope, path);
        self.visiting.remove(&key);
        result
    }

    fn walk_inner(&mut self, scope: Scope, path: &[&str]) -> Option<String> {
        let mut found = Vec::new();
        self.collect(&scope, path, &mut found, &mut BTreeSet::new())?;
        if found.len() != 1 {
            return None;
        }
        match found.pop()? {
            Candidate::File(file) => Some(file),
            Candidate::Module(next) => self.walk(next, &path[1..]),
            Candidate::Import(target) => {
                let mut components: Vec<&str> = target.iter().map(String::as_str).collect();
                components.extend_from_slice(&path[1..]);
                if components.first() == Some(&"crate") {
                    components.remove(0);
                    let root = self.root.clone();
                    let root_scope =
                        self.file_scope(&root, Path::new(&root).parent()?.to_path_buf())?;
                    self.walk(root_scope, &components)
                } else {
                    self.walk(scope, &components)
                }
            }
        }
    }
}

enum Candidate {
    File(String),
    Module(Scope),
    Import(Vec<String>),
}
