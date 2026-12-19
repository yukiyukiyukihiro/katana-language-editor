use super::{WorkspaceDiagnosticNavigationError, WorkspaceDiagnosticRow};
use katana_markdown_linter::rules::markdown::{
    DiagnosticSeverity as LintSeverity, RuleParityStatus,
};
use katana_markdown_linter::{LintResult, LocaleService, LocalizedDiagnostic};
use katana_ui_core::molecule::{DiagnosticItem, DiagnosticLocation, DiagnosticSeverity};

impl WorkspaceDiagnosticRow {
    pub fn presentation(
        &self,
        language: &str,
    ) -> Result<DiagnosticItem, WorkspaceDiagnosticNavigationError> {
        let diagnostic = &self.diagnostic;
        let meta = diagnostic
            .official_meta
            .as_ref()
            .ok_or(WorkspaceDiagnosticNavigationError::StaleDiagnostic)?;
        let severity = match diagnostic.severity {
            LintSeverity::Error => DiagnosticSeverity::Error,
            LintSeverity::Warning => DiagnosticSeverity::Warning,
            LintSeverity::Info => DiagnosticSeverity::Info,
        };
        let rule_label = match meta.parity {
            RuleParityStatus::Experimental => format!("{} (Exp)", meta.code),
            RuleParityStatus::Official => meta.code.to_owned(),
            RuleParityStatus::Hidden => {
                return Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic);
            }
        };
        Ok(DiagnosticItem::new(
            self.id.as_str(),
            severity,
            self.localized_message(language),
            self.display_location()?,
        )
        .source(rule_label))
    }

    fn display_location(&self) -> Result<DiagnosticLocation, WorkspaceDiagnosticNavigationError> {
        let diagnostic = &self.diagnostic;
        let file = diagnostic
            .file
            .file_name()
            .ok_or(WorkspaceDiagnosticNavigationError::InvalidDisplayLocation)?;
        Ok(DiagnosticLocation::new(
            file.to_string_lossy(),
            display_index(diagnostic.range.start_line)?,
            display_index(diagnostic.range.start_column)?,
        ))
    }

    fn localized_message(&self, language: &str) -> String {
        let result: LintResult = self.diagnostic.clone().into();
        let locale = LocaleService::resolve_code(language);
        LocalizedDiagnostic::from_result(&result, locale).message
    }
}

fn display_index(index: usize) -> Result<u32, WorkspaceDiagnosticNavigationError> {
    u32::try_from(index).map_err(|_| WorkspaceDiagnosticNavigationError::InvalidDisplayLocation)
}
