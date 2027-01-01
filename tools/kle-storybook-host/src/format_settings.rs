use katana_markdown_linter::{Error, LintOptions, MarkdownLintConfig};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const BUNDLED_CONFIG: &str = include_str!("../assets/katana-markdownlint.json");

#[derive(Debug, Clone)]
pub struct FormatSettings {
    pub enabled: bool,
    pub workspace_local: bool,
    pub workspace_root: Option<PathBuf>,
    pub global_config_file: PathBuf,
    pub ignored_rules: BTreeSet<String>,
}

#[derive(Debug)]
pub struct ResolvedFormatSettings {
    pub enabled: bool,
    pub options: LintOptions,
    pub origin: FormatConfigOrigin,
    pub rejected: Option<RejectedFormatConfig>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FormatConfigOrigin {
    Disabled,
    BundledDefault,
    File(PathBuf),
}

#[derive(Debug)]
pub struct RejectedFormatConfig {
    pub path: PathBuf,
    pub error: Error,
}

impl FormatSettings {
    pub(crate) fn for_workspace(
        settings: &Value,
        root: Option<&Path>,
        global_config_file: PathBuf,
    ) -> Self {
        let linter = &settings["linter"];
        let ignored_rules = linter["rule_severity"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(_, severity)| severity.as_str() == Some("ignore"))
            .map(|(rule, _)| rule.clone())
            .collect();
        Self {
            enabled: linter["enabled"].as_bool().unwrap_or(true),
            workspace_local: linter["use_workspace_local_config"]
                .as_bool()
                .unwrap_or(false),
            workspace_root: root.map(Path::to_path_buf),
            global_config_file,
            ignored_rules,
        }
    }

    pub(crate) fn bundled() -> Self {
        Self::for_workspace(&Value::Null, None, PathBuf::new())
    }

    pub fn resolve(&self) -> Result<ResolvedFormatSettings, Error> {
        if !self.enabled {
            return Ok(ResolvedFormatSettings {
                enabled: false,
                options: LintOptions::default(),
                origin: FormatConfigOrigin::Disabled,
                rejected: None,
            });
        }

        let (config, origin, rejected) = self.load_config()?;
        Ok(Self::finish(config, origin, rejected, &self.ignored_rules))
    }

    fn load_config(
        &self,
    ) -> Result<
        (
            MarkdownLintConfig,
            FormatConfigOrigin,
            Option<RejectedFormatConfig>,
        ),
        Error,
    > {
        let loaded = match self.selected_config() {
            Some(path) => match MarkdownLintConfig::load(&path) {
                Ok(config) => (config, FormatConfigOrigin::File(path), None),
                Err(error) => (
                    bundled_config()?,
                    FormatConfigOrigin::BundledDefault,
                    Some(RejectedFormatConfig { path, error }),
                ),
            },
            None => (bundled_config()?, FormatConfigOrigin::BundledDefault, None),
        };
        Ok(loaded)
    }

    fn finish(
        config: MarkdownLintConfig,
        origin: FormatConfigOrigin,
        rejected: Option<RejectedFormatConfig>,
        ignored_rules: &BTreeSet<String>,
    ) -> ResolvedFormatSettings {
        let mut options = config.to_lint_options();
        for rule in ignored_rules {
            options.rules.entry(rule.clone()).or_default().enabled = false;
        }

        ResolvedFormatSettings {
            enabled: true,
            options,
            origin,
            rejected,
        }
    }

    fn selected_config(&self) -> Option<PathBuf> {
        self.workspace_config().or_else(|| {
            self.global_config_file
                .exists()
                .then(|| self.global_config_file.clone())
        })
    }

    fn workspace_config(&self) -> Option<PathBuf> {
        if !self.workspace_local {
            return None;
        }
        let root = self.workspace_root.as_ref()?;
        [".markdownlint.json", ".markdownlint.jsonc"]
            .into_iter()
            .map(|name| root.join(name))
            .find(|path| path.exists())
    }
}

#[cfg(test)]
#[path = "format_settings_tests.rs"]
mod tests;

fn bundled_config() -> Result<MarkdownLintConfig, Error> {
    let raw: Value = serde_json::from_str(BUNDLED_CONFIG)
        .map_err(|error| Error::new(format!("bundled config JSON is invalid: {error}")))?;
    let config = MarkdownLintConfig { raw };
    let errors = config.validate_cached_rules();
    if !errors.is_empty() {
        return Err(Error::new(format!("bundled config is invalid: {errors:?}")));
    }
    Ok(config)
}
