use super::{WorkspaceAppOwner, WorkspaceDiagnosticSource};
use crate::format_settings::{FormatConfigOrigin, FormatSettings, RejectedFormatConfig};
use katana_markdown_linter::rules::markdown::{
    DiagnosticSeverity, MarkdownDiagnostic, MarkdownLinterOps,
};
use katana_markdown_linter::{LintOptions, Severity};
use serde_json::Value;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

mod cache;
mod md013;

pub(super) use cache::DiagnosticCache;

#[derive(Debug)]
pub struct WorkspaceDiagnosticReport {
    pub diagnostics: Vec<MarkdownDiagnostic>,
    pub config_origin: FormatConfigOrigin,
    pub rejected_config: Option<RejectedFormatConfig>,
}

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceDiagnosticError {
    #[error(transparent)]
    Source(#[from] crate::HostError),
    #[error("diagnostics configuration failed: {0}")]
    Configuration(#[source] katana_markdown_linter::Error),
    #[error("markdown diagnostics panicked for {0:?}")]
    Evaluation(PathBuf),
}

impl WorkspaceAppOwner {
    /// 明示的な更新時にだけ評価し、描画には保持済みの確定結果を渡す。
    pub fn diagnostic_report(
        &mut self,
    ) -> Result<WorkspaceDiagnosticReport, WorkspaceDiagnosticError> {
        let settings = self.context.documents.settings();
        let config = FormatSettings::for_workspace(
            &settings,
            self.context.workspace.root.as_deref(),
            self.context.store.markdown_config_path(),
        )
        .resolve()
        .map_err(WorkspaceDiagnosticError::Configuration)?;
        if config.enabled {
            let sources = self.diagnostic_sources()?;
            self.diagnostics
                .refresh(sources, &config.options, &settings)?;
        } else {
            self.diagnostics = DiagnosticCache::default();
        }
        Ok(WorkspaceDiagnosticReport {
            diagnostics: self.open_tab_diagnostics().cloned().collect(),
            config_origin: config.origin,
            rejected_config: config.rejected,
        })
    }

    pub fn open_tab_diagnostics(&self) -> impl Iterator<Item = &MarkdownDiagnostic> {
        self.coordinator
            .registry_for_owner()
            .owner_diagnostic_records()
            .flat_map(move |(_, path, _)| self.diagnostics.for_path(path))
    }
}

fn evaluate(
    source: &WorkspaceDiagnosticSource,
    options: &LintOptions,
    settings: &Value,
) -> Result<Vec<MarkdownDiagnostic>, WorkspaceDiagnosticError> {
    catch_unwind(AssertUnwindSafe(|| {
        let mut severity = severity_map(options, settings);
        if md013::has_unsafe_boundary(options, &source.path, &source.text) {
            severity.insert(md013::RULE_ID, None);
        }
        MarkdownLinterOps::evaluate_all(&source.path, &source.text, true, &severity, &options.rules)
    }))
    .map_err(|_| WorkspaceDiagnosticError::Evaluation(source.path.clone()))
}

fn severity_map<'a>(
    options: &'a LintOptions,
    settings: &'a Value,
) -> HashMap<&'a str, Option<DiagnosticSeverity>> {
    let default = match options.default_severity {
        Severity::Error => DiagnosticSeverity::Error,
        Severity::Warning => DiagnosticSeverity::Warning,
        Severity::Info => DiagnosticSeverity::Info,
    };
    let mut map = HashMap::new();
    for (id, rule) in &options.rules {
        map.insert(id.as_str(), rule.enabled.then_some(default));
    }
    if let Some(overrides) = settings["linter"]["rule_severity"].as_object() {
        for (id, value) in overrides {
            if options.rules.get(id).is_none_or(|rule| rule.enabled)
                && let Some(severity) = override_severity(value)
            {
                map.insert(id.as_str(), severity);
            }
        }
    }
    map
}

fn override_severity(value: &Value) -> Option<Option<DiagnosticSeverity>> {
    match value.as_str()? {
        "error" => Some(Some(DiagnosticSeverity::Error)),
        "warning" => Some(Some(DiagnosticSeverity::Warning)),
        "ignore" => Some(None),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
