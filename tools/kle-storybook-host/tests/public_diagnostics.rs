use egui::{Event, Key, Modifiers, accesskit};
use katana_markdown_linter::{LintOptions, MarkdownLinter};
use katana_ui_core::molecule::{
    DiagnosticId, DiagnosticItem, DiagnosticLocation, DiagnosticSeverity, DiagnosticsListEvent,
};
use std::{fs, path::Path};

#[path = "public_diagnostics/preview.rs"]
mod preview;
#[path = "public_diagnostics/retained.rs"]
mod retained;
#[path = "public_diagnostics/scopes.rs"]
mod scopes;
#[path = "public_diagnostics/status_toggle.rs"]
mod status_toggle;
#[path = "support/root_transport.rs"]
mod transport;
#[path = "public_diagnostics/workspace.rs"]
mod workspace;
use retained::RetainedDiagnostics;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const SOURCE: &str = "# Document\n\nA paragraph without a final newline";
const RULE_ID: &str = "MD047";

#[test]
fn public_root_forwards_accesskit_selection_for_an_actual_markdown_diagnostic() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, SOURCE)?;
    let diagnostic = lint_document(&path)?;
    let label = format!("Warning: {}", diagnostic.message);
    let mut root = RetainedDiagnostics::new(diagnostic)?;
    let node = root.target(&label)?;
    root.frame(vec![accesskit_click(node)])?;
    root.frame(Vec::new())?;
    assert_eq!(
        root.dispatch.diagnostics.as_slice(),
        &[DiagnosticsListEvent::DiagnosticSelected {
            id: DiagnosticId::new(RULE_ID),
        }]
    );
    assert_eq!(fs::read_to_string(path)?, SOURCE);
    Ok(())
}

#[test]
fn diagnostic_enter_opens_the_workspace_document_and_requests_the_linted_line() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, SOURCE)?;
    let diagnostic = lint_document(&path)?;
    let line = usize::try_from(diagnostic.location.line)?;
    let label = format!("Warning: {}", diagnostic.message);
    let target = workspace::WorkspaceDiagnosticTarget::new(directory.path(), path, line)?;
    let dispatch = target.dispatcher(diagnostic.id.clone());
    let mut root = RetainedDiagnostics::new(diagnostic)?;
    root.dispatch = dispatch;
    let node = root.target(&label)?;
    root.frame(vec![accesskit_click(node)])?;
    root.frame(vec![enter()])?;
    root.frame(Vec::new())?;
    assert_eq!(
        root.dispatch.diagnostics.as_slice(),
        &[
            DiagnosticsListEvent::DiagnosticSelected {
                id: DiagnosticId::new(RULE_ID)
            },
            DiagnosticsListEvent::NavigateRequested {
                id: DiagnosticId::new(RULE_ID)
            },
        ]
    );
    target.assert_jump(SOURCE)
}

fn enter() -> Event {
    Event::Key {
        key: Key::Enter,
        physical_key: Some(Key::Enter),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::default(),
    }
}

fn accesskit_click(target_node: accesskit::NodeId) -> Event {
    Event::AccessKitActionRequest(accesskit::ActionRequest {
        action: accesskit::Action::Click,
        target_node,
        target_tree: accesskit::TreeId::ROOT,
        data: None,
    })
}

fn lint_document(path: &Path) -> TestResult<DiagnosticItem> {
    lint_document_rule(path, RULE_ID)
}

fn lint_document_rule(path: &Path, rule: &str) -> TestResult<DiagnosticItem> {
    let diagnostics = MarkdownLinter::lint(&fs::read_to_string(path)?, &LintOptions::default())?;
    let diagnostic = diagnostics
        .iter()
        .find(|entry| entry.rule_id == rule)
        .ok_or_else(|| format!("{rule} was not reported"))?;
    let file_name = path
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .ok_or("diagnostic file name is not UTF-8")?;
    Ok(DiagnosticItem::new(
        rule,
        DiagnosticSeverity::Warning,
        &diagnostic.message,
        DiagnosticLocation::new(
            file_name,
            u32::try_from(diagnostic.line)?,
            u32::try_from(diagnostic.column)?,
        ),
    ))
}
