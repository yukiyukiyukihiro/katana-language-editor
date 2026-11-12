use super::{RetainedDiagnostics, TestResult, accesskit_click, lint_document_rule};
use katana_markdown_linter::{LintOptions, MarkdownLinter};
use katana_ui_core::molecule::{
    CodeDiff, CodeDiffLine, CodeDiffLineKind, DiagnosticAction, DiagnosticFixPreview, DiagnosticId,
    DiagnosticsListEvent,
};
use std::fs;

const SOURCE: &str = "# Document\n\nTrailing spaces   \n";
const RULE: &str = "MD009";

#[test]
fn diagnostic_disclosure_previews_the_real_fix_without_writing_the_file() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, SOURCE)?;
    let diagnostic = lint_document_rule(&path, RULE)?;
    let preview = fix_preview(&fs::read_to_string(&path)?, diagnostic.location.line)?;
    let mut root = RetainedDiagnostics::new(diagnostic.fix_preview(preview))?;

    let expand = root.target("展開")?;
    root.frame(vec![accesskit_click(expand)])?;
    let collapse = root.target("折りたたむ")?;
    assert_eq!(fs::read_to_string(&path)?, SOURCE);
    root.frame(vec![accesskit_click(collapse)])?;
    root.target("展開")?;
    assert_preview_events(&root.dispatch.diagnostics);
    assert_eq!(fs::read_to_string(path)?, SOURCE);
    Ok(())
}

#[test]
fn diagnostic_quickfix_forwards_the_real_diagnostic_id_once_to_the_host() -> TestResult {
    const LABEL: &str = "末尾の空白を修正";
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, SOURCE)?;
    let diagnostic = lint_document_rule(&path, RULE)?;
    let preview = fix_preview(&fs::read_to_string(&path)?, diagnostic.location.line)?;
    let item = diagnostic
        .fix_preview(preview)
        .quickfix(DiagnosticAction::new("apply-trailing-space-fix", LABEL));
    let mut root = RetainedDiagnostics::new(item)?;
    let node = root.target(LABEL)?;
    root.frame(vec![accesskit_click(node)])?;
    root.frame(Vec::new())?;
    assert_eq!(
        root.dispatch.diagnostics.as_slice(),
        &[DiagnosticsListEvent::DiagnosticFixApplied {
            id: DiagnosticId::new(RULE),
        }],
    );
    assert_eq!(fs::read_to_string(path)?, SOURCE);
    Ok(())
}

fn fix_preview(content: &str, line: u32) -> TestResult<DiagnosticFixPreview> {
    let fixes = MarkdownLinter::lint(content, &LintOptions::default())?
        .into_iter()
        .filter(|entry| entry.rule_id == RULE)
        .collect::<Vec<_>>();
    let fixed = MarkdownLinter::fix_with_results(content, &fixes);
    assert_eq!(fixed.applied_fixes, 1);
    let line = usize::try_from(line)?;
    let line_index = line.checked_sub(1).ok_or("diagnostic line is zero")?;
    let before = content
        .lines()
        .nth(line_index)
        .ok_or("original line missing")?;
    let after = fixed
        .content
        .lines()
        .nth(line_index)
        .ok_or("fixed line missing")?;
    assert_eq!((before, after), ("Trailing spaces   ", "Trailing spaces"));
    let diff = CodeDiff::new("修正プレビュー")
        .line(diff_line(
            Some(line),
            None,
            CodeDiffLineKind::Removed,
            before,
        ))
        .line(diff_line(None, Some(line), CodeDiffLineKind::Added, after));
    Ok(DiagnosticFixPreview::new(diff))
}

fn diff_line(
    old_number: Option<usize>,
    new_number: Option<usize>,
    kind: CodeDiffLineKind,
    text: &str,
) -> CodeDiffLine {
    CodeDiffLine {
        old_number,
        new_number,
        kind,
        text: text.to_owned(),
    }
}

fn assert_preview_events(events: &[DiagnosticsListEvent]) {
    assert!(matches!(events, [
        DiagnosticsListEvent::DiagnosticFixPreviewToggled { id: opened, expanded: true },
        DiagnosticsListEvent::DiagnosticFixPreviewToggled { id: closed, expanded: false },
    ] if opened.as_str() == RULE && closed.as_str() == RULE));
}
