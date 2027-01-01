use super::{Case, TestResult};
use katana_markdown_linter::{LintResult, Locale, LocalizedDiagnostic};
use katana_ui_core::molecule::DiagnosticSeverity;

#[test]
fn diagnostic_presentation_carries_localized_display_fields_not_host_targets() -> TestResult {
    let case = Case::new()?;
    let (navigation, id) = case.issue()?;
    let row = navigation
        .rows()
        .iter()
        .find(|row| row.id() == &id)
        .ok_or("diagnostic row")?;
    let item = row.presentation("ja")?;
    let result: LintResult = row.diagnostic.clone().into();
    let expected = LocalizedDiagnostic::from_result(&result, Locale::Ja);
    assert_eq!(item.id, id);
    assert_eq!(item.message, expected.message);
    assert_eq!(item.severity, DiagnosticSeverity::Warning);
    assert_eq!(item.location.file, "diagnostic.md");
    assert_eq!(item.location.line, u32::try_from(result.line)?);
    assert_eq!(item.location.column, u32::try_from(result.column)?);
    assert_eq!(item.source, "MD047");
    assert!(
        item.quickfix.is_none() && item.supplemental_action.is_none() && item.fix_preview.is_none()
    );
    Ok(())
}
