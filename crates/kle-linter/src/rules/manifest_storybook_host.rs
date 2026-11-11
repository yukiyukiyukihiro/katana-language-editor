use crate::diagnostics::{KleLintError, Violation};
use std::path::Path;

use super::super::manifest_reader::ManifestReader;

const FORBIDDEN_DEPENDENCIES: &[&str] = &[
    "egui",
    "eframe",
    "fontdb",
    "resvg",
    "tiny_skia",
    "tiny-skia",
    "swash",
    "fontdue",
    "rustybuzz",
];

pub(super) struct ManifestStorybookHostBoundary;

impl ManifestStorybookHostBoundary {
    pub(super) fn check(path: &Path, violations: &mut Vec<Violation>) -> Result<(), KleLintError> {
        if !Self::exists(path)? {
            return Ok(());
        }
        let manifest = ManifestReader::read(path)?;
        let workspace = Self::read_workspace_manifest(path)?;
        Self::check_direct_tables(path, &manifest, workspace.as_ref(), violations);
        Self::check_target_tables(path, &manifest, workspace.as_ref(), violations);
        Ok(())
    }

    fn check_direct_tables(
        path: &Path,
        manifest: &toml::Value,
        workspace: Option<&toml::Value>,
        violations: &mut Vec<Violation>,
    ) {
        for table in ["dependencies", "dev-dependencies", "build-dependencies"] {
            if let Some(dependencies) = manifest.get(table).and_then(toml::Value::as_table) {
                Self::check_dependency_table(
                    path,
                    dependencies,
                    workspace,
                    table == "dev-dependencies",
                    violations,
                );
            }
        }
    }

    fn check_target_tables(
        path: &Path,
        manifest: &toml::Value,
        workspace: Option<&toml::Value>,
        violations: &mut Vec<Violation>,
    ) {
        let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) else {
            return;
        };
        for target in targets.values() {
            for table in ["dependencies", "dev-dependencies", "build-dependencies"] {
                let Some(dependencies) = target.get(table).and_then(toml::Value::as_table) else {
                    continue;
                };
                Self::check_dependency_table(path, dependencies, workspace, false, violations);
            }
        }
    }

    fn check_dependency_table(
        path: &Path,
        dependencies: &toml::map::Map<String, toml::Value>,
        workspace: Option<&toml::Value>,
        allow_direct_dev_egui: bool,
        violations: &mut Vec<Violation>,
    ) {
        for (name, dependency) in dependencies {
            if !Self::is_forbidden_dependency(name, dependency, workspace, allow_direct_dev_egui) {
                continue;
            }
            violations.push(Violation::new(
                path.to_path_buf(),
                1,
                1,
                "storybook-host-ui-dependency",
                format!("independent-storybook-host must delegate UI and text rendering; `{name}` is forbidden."),
            ));
        }
    }

    fn read_workspace_manifest(path: &Path) -> Result<Option<toml::Value>, KleLintError> {
        for ancestor in path.ancestors().skip(1) {
            let candidate = ancestor.join("Cargo.toml");
            if !Self::exists(&candidate)? {
                continue;
            }
            let value = ManifestReader::read(&candidate)?;
            if value.get("workspace").is_some() {
                return Ok(Some(value));
            }
        }
        Ok(None)
    }

    fn exists(path: &Path) -> Result<bool, KleLintError> {
        path.try_exists().map_err(|source| KleLintError::Read {
            path: path.to_path_buf(),
            source,
        })
    }

    fn is_forbidden_dependency(
        name: &str,
        dependency: &toml::Value,
        workspace: Option<&toml::Value>,
        allow_direct_dev_egui: bool,
    ) -> bool {
        let is_workspace_dependency = dependency
            .get("workspace")
            .and_then(toml::Value::as_bool)
            .is_some_and(|it| it);
        let inherited = is_workspace_dependency
            .then(|| workspace.and_then(|value| ManifestReader::workspace_dependency(value, name)))
            .flatten();
        let package = inherited
            .and_then(|value| value.get("package"))
            .and_then(toml::Value::as_str)
            .or_else(|| dependency.get("package").and_then(toml::Value::as_str))
            .unwrap_or(name);
        let forbidden =
            FORBIDDEN_DEPENDENCIES.contains(&name) || FORBIDDEN_DEPENDENCIES.contains(&package);
        let allowed = allow_direct_dev_egui
            && is_workspace_dependency
            && dependency.as_table().is_some_and(|table| table.len() == 1)
            && inherited.is_some()
            && name == "egui"
            && package == "egui";
        forbidden && !allowed
    }
}
