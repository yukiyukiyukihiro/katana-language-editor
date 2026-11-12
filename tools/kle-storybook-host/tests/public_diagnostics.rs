use egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Vec2, accesskit};
use katana_language_editor_egui::KucRootBinding;
use katana_markdown_linter::{LintOptions, MarkdownLinter};
use katana_ui_core::{
    atom::TextArea,
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
        EguiTextCommandSurfacePresentation, KucRootEventBatchContext,
        StatusDiagnosticsProjectionLease, TextCommandSurfaceStyle,
    },
    molecule::{
        DiagnosticId, DiagnosticItem, DiagnosticLocation, DiagnosticSeverity, DiagnosticsList,
        DiagnosticsListEvent,
    },
    text_surface::{TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport},
};
use std::{fs, path::Path};

#[path = "public_diagnostics/preview.rs"]
mod preview;
#[path = "public_diagnostics/scopes.rs"]
mod scopes;
#[path = "public_diagnostics/status_toggle.rs"]
mod status_toggle;
#[path = "support/root_transport.rs"]
mod transport;
#[path = "public_diagnostics/workspace.rs"]
mod workspace;
use transport::RootDispatch;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const SOURCE: &str = "# Document\n\nA paragraph without a final newline";
const RULE_ID: &str = "MD047";

struct RetainedDiagnostics {
    context: Context,
    root: KucRootBinding,
    dispatch: RootDispatch,
}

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

impl RetainedDiagnostics {
    fn new(item: DiagnosticItem) -> TestResult<Self> {
        Self::with_list(DiagnosticsList::new("Problems").item(item))
    }

    fn with_list(list: DiagnosticsList) -> TestResult<Self> {
        Self::with_status_diagnostics(
            StatusDiagnosticsProjectionLease::new().with_diagnostics_list(list),
        )
    }

    fn with_status_diagnostics(projection: StatusDiagnosticsProjectionLease) -> TestResult<Self> {
        let context = Context::default();
        context.enable_accesskit();
        let lease = EguiTextCommandSurfaceHostProjectionLease::new(
            presentation_token()?,
            |_: KucRootEventBatchContext| Ok(None),
        )
        .with_status_diagnostics(projection);
        Ok(Self {
            context,
            root: KucRootBinding::new(lease)
                .map_err(|error| format!("diagnostics root: {error:?}"))?,
            dispatch: RootDispatch::default(),
        })
    }

    fn frame(&mut self, events: Vec<Event>) -> TestResult<Option<accesskit::TreeUpdate>> {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0))),
            events,
            ..RawInput::default()
        };
        let mut rendered = None;
        let mut output = self.context.run_ui(input, |ui| {
            rendered = Some(
                egui::CentralPanel::default()
                    .show(ui, |ui| self.root.show_current_unforwarded(ui))
                    .inner,
            );
        });
        let tree = output.platform_output.accesskit_update.take();
        output.drop_without_applying_deltas();
        let pending = rendered
            .ok_or("diagnostics root did not render")?
            .map_err(|error| format!("diagnostics render: {error:?}"))?;
        let (_, receipt) = self
            .root
            .forward_unforwarded(pending, &mut self.dispatch)
            .map_err(|error| format!("diagnostics forward: {error:?}"))?;
        assert!(receipt.consumed_once());
        Ok(tree)
    }

    fn target(&mut self, label: &str) -> TestResult<accesskit::NodeId> {
        let tree = self
            .frame(Vec::new())?
            .ok_or("missing diagnostics AccessKit tree")?;
        let matches = tree
            .nodes
            .iter()
            .filter(|(_, node)| node.label() == Some(label))
            .collect::<Vec<_>>();
        let [(id, node)] = matches.as_slice() else {
            return Err(format!("expected one {label} node, found {}", matches.len()).into());
        };
        assert!(!node.is_hidden());
        assert!(node.supports_action(accesskit::Action::Click));
        Ok(*id)
    }
}

fn presentation_token()
-> TestResult<katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken> {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("public-diagnostics-document")
            .value(SOURCE)
            .readonly(true),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 1200, 120),
    ));
    Ok(EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"public-diagnostics-root",
        EguiTextCommandSurfacePresentation {
            text_state_id: None,
            text: TextSurfacePresentation::from_props(text.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard()?,
    )?)
}
