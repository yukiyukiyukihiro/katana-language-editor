use crate::diagnostics::KleLintError;
use crate::span::SpanOps;
use ignore::WalkBuilder;
use std::path::{Path, PathBuf};

pub struct SourceFile {
    path: PathBuf,
    source: String,
    syntax: syn::File,
}

impl SourceFile {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn syntax(&self) -> &syn::File {
        &self.syntax
    }

    pub fn is_under(&self, root: &Path) -> bool {
        self.path.starts_with(root)
    }
}

pub struct WorkspaceModel {
    root: PathBuf,
    rust_files: Vec<SourceFile>,
}

impl WorkspaceModel {
    pub fn load(root: &Path) -> Result<Self, KleLintError> {
        let mut rust_files = Vec::new();
        for (target, include_ignored) in Self::target_roots(root) {
            rust_files.extend(Self::collect_rs_files(&target, include_ignored)?);
        }
        Ok(Self {
            root: root.to_path_buf(),
            rust_files,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn rust_files(&self) -> &[SourceFile] {
        &self.rust_files
    }

    fn target_roots(root: &Path) -> Vec<(PathBuf, bool)> {
        vec![
            (root.join("crates/kle-linter/src"), false),
            (root.join("crates/kle-linter/tests"), false),
            (root.join("crates/katana-language-editor/src"), false),
            (root.join("crates/katana-language-editor-egui/src"), false),
            (root.join("crates/katana-language-editor-floem/src"), false),
            (root.join("tools/kle-storybook/src"), false),
            (root.join("tools/kle-storybook-host/src"), false),
            (root.join("tools/kle-storybook/tests"), false),
            (root.join("tools/kle-kuc-contract-check/src"), false),
            (root.join("tools/katana-authoring-oracle/src"), false),
            (root.join("src"), true),
        ]
    }

    fn collect_rs_files(
        root: &Path,
        include_ignored: bool,
    ) -> Result<Vec<SourceFile>, KleLintError> {
        let mut files = Vec::new();
        if !Self::check_root_exists(root, root.try_exists())? {
            return Ok(files);
        }
        for entry in WalkBuilder::new(root)
            .standard_filters(!include_ignored)
            .build()
        {
            let entry = entry.map_err(|error| Self::walk_error(root, error))?;
            let path = entry.path();
            if Self::is_rust_file(path) {
                files.push(Self::parse_file(path)?);
            }
        }
        files.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(files)
    }

    fn walk_error(
        root: &Path,
        error: impl std::error::Error + Send + Sync + 'static,
    ) -> KleLintError {
        KleLintError::Read {
            path: root.to_path_buf(),
            source: std::io::Error::other(error),
        }
    }

    fn check_root_exists(root: &Path, exists: std::io::Result<bool>) -> Result<bool, KleLintError> {
        exists.map_err(|source| KleLintError::Read {
            path: root.to_path_buf(),
            source,
        })
    }

    fn is_rust_file(path: &Path) -> bool {
        path.is_file() && path.extension().is_some_and(|extension| extension == "rs")
    }

    fn parse_file(path: &Path) -> Result<SourceFile, KleLintError> {
        let source = std::fs::read_to_string(path).map_err(|source| KleLintError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        let syntax = syn::parse_file(&source).map_err(|source| {
            let location = SpanOps::start(source.span());
            KleLintError::RustParse {
                path: path.to_path_buf(),
                line: location.line,
                column: location.column,
                message: source.to_string(),
            }
        })?;
        Ok(SourceFile {
            path: path.to_path_buf(),
            source,
            syntax,
        })
    }
}

#[cfg(test)]
#[path = "workspace_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "workspace_inventory_tests.rs"]
mod inventory_tests;
