use crate::diagnostics::KleLintError;
use std::path::Path;

use super::super::manifest_reader::ManifestReader;

const FORBIDDEN_BACKENDS: &[&str] = &[
    "arboard",
    "rfd",
    "clipboard_rs",
    "clipboard-rs",
    "clipboard_rs_core",
    "native_dialog",
    "native-dialog",
    "native_dialog_derive",
    "copypasta",
    "clipboard",
    "wl-clipboard-rs",
    "wl_clipboard_rs",
    "x11-clipboard",
    "x11_clipboard",
    "tinyfiledialogs",
];

pub(super) struct NeutralManifestIoBoundary;

impl NeutralManifestIoBoundary {
    pub(super) fn dependency_names(manifest: &toml::Value) -> Vec<String> {
        let mut names = ManifestReader::dependency_names(manifest);
        for table in Self::dependency_tables(manifest) {
            let Some(dependencies) = table.as_table() else {
                continue;
            };
            for (name, value) in dependencies {
                names.push(name.to_string());
                if let Some(package) = value.get("package").and_then(toml::Value::as_str) {
                    names.push(package.to_string());
                }
            }
        }
        names.sort();
        names.dedup();
        names
    }

    pub(super) fn is_forbidden(
        path: &Path,
        manifest: &toml::Value,
        dependency: &str,
    ) -> Result<bool, KleLintError> {
        if FORBIDDEN_BACKENDS.contains(&dependency) {
            return Ok(true);
        }
        let Some(workspace) = Self::read_workspace_manifest(path)? else {
            return Ok(false);
        };
        Ok(Self::dependency_tables(manifest).any(|table| {
            table.get(dependency).is_some_and(|value| {
                ManifestReader::is_workspace_dependency(value)
                    && ManifestReader::workspace_dependency(&workspace, dependency)
                        .and_then(|value| value.get("package"))
                        .and_then(toml::Value::as_str)
                        .is_some_and(|package| FORBIDDEN_BACKENDS.contains(&package))
            })
        }))
    }

    fn read_workspace_manifest(path: &Path) -> Result<Option<toml::Value>, KleLintError> {
        for ancestor in path.ancestors().skip(1) {
            let candidate = ancestor.join("Cargo.toml");
            let exists = candidate
                .try_exists()
                .map_err(|source| KleLintError::Read {
                    path: candidate.clone(),
                    source,
                })?;
            if !exists {
                continue;
            }
            let manifest = ManifestReader::read(&candidate)?;
            if manifest.get("workspace").is_some() {
                return Ok(Some(manifest));
            }
        }
        Ok(None)
    }

    fn dependency_tables(manifest: &toml::Value) -> impl Iterator<Item = &toml::Value> {
        let direct = ["dependencies", "dev-dependencies", "build-dependencies"]
            .into_iter()
            .filter_map(|name| manifest.get(name));
        let target = manifest
            .get("target")
            .and_then(toml::Value::as_table)
            .into_iter()
            .flat_map(|targets| targets.values())
            .flat_map(|target| {
                ["dependencies", "dev-dependencies", "build-dependencies"]
                    .into_iter()
                    .filter_map(move |name| target.get(name))
            });
        direct.chain(target)
    }
}
