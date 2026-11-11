use std::path::{Component, Path, PathBuf};

use super::Resolver;

pub(super) fn key(path: &Path) -> Option<String> {
    Some(path.to_str()?.replace(std::path::MAIN_SEPARATOR, "/"))
}

#[derive(Clone)]
pub(super) struct Scope {
    pub(super) file: String,
    pub(super) directory: PathBuf,
    pub(super) items: Vec<syn::Item>,
}

pub(super) fn clean_path(path: &Path) -> Option<PathBuf> {
    if path
        .components()
        .any(|c| !matches!(c, Component::Normal(_) | Component::RootDir))
    {
        return None;
    }
    Some(path.to_path_buf())
}

pub(super) fn unconditional(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().all(|attribute| {
        [
            "allow",
            "warn",
            "deny",
            "forbid",
            "doc",
            "derive",
            "repr",
            "deprecated",
            "must_use",
            "non_exhaustive",
        ]
        .iter()
        .any(|name| attribute.path().is_ident(*name))
    })
}

impl Resolver<'_> {
    pub(super) fn file_scope(&self, file: &str, directory: PathBuf) -> Option<Scope> {
        let parsed = syn::parse_file(self.sources.get(file)?).ok()?;
        if !unconditional(&parsed.attrs) {
            return None;
        }
        Some(Scope {
            file: file.to_owned(),
            directory,
            items: parsed.items,
        })
    }
}
