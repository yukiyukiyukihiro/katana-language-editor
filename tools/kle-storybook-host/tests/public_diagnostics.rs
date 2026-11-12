use egui::{Context, Event, Pos2, RawInput, Rect, Vec2, accesskit};
use katana_markdown_linter::{LintOptions, MarkdownLinter};
use katana_ui_core::{
    atom::TextArea,
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
        EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
        EguiTextCommandSurfaceRootFactory, KucRootEventBatchContext,
        StatusDiagnosticsProjectionLease, TextCommandSurfaceStyle,
    },
    molecule::{
        DiagnosticId, DiagnosticItem, DiagnosticLocation, DiagnosticSeverity, DiagnosticsList,
        DiagnosticsListEvent,
    },
    text_surface::{TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport},
};
use std::{cell::RefCell, fs, path::Path, rc::Rc};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const SOURCE: &str = "# Document\n\nA paragraph without a final newline";
const RULE_ID: &str = "MD047";

struct RetainedDiagnostics {
    context: Context,
    root: EguiTextCommandSurfaceHostRoot,
    delivered: Rc<RefCell<Vec<DiagnosticsListEvent>>>,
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
    root.frame(vec![Event::AccessKitActionRequest(
        accesskit::ActionRequest {
            action: accesskit::Action::Click,
            target_node: node,
            target_tree: accesskit::TreeId::ROOT,
            data: None,
        },
    )])?;
    assert_eq!(
        root.delivered.borrow().as_slice(),
        &[DiagnosticsListEvent::DiagnosticSelected {
            id: DiagnosticId::new(RULE_ID),
        }]
    );
    assert_eq!(fs::read_to_string(path)?, SOURCE);
    Ok(())
}

fn lint_document(path: &Path) -> TestResult<DiagnosticItem> {
    let diagnostics = MarkdownLinter::lint(&fs::read_to_string(path)?, &LintOptions::default())?;
    let diagnostic = diagnostics
        .iter()
        .find(|entry| entry.rule_id == RULE_ID)
        .ok_or("MD047 was not reported")?;
    Ok(DiagnosticItem::new(
        RULE_ID,
        DiagnosticSeverity::Warning,
        &diagnostic.message,
        DiagnosticLocation::new(
            "document.md",
            u32::try_from(diagnostic.line)?,
            u32::try_from(diagnostic.column)?,
        ),
    ))
}

impl RetainedDiagnostics {
    fn new(item: DiagnosticItem) -> TestResult<Self> {
        let context = Context::default();
        context.enable_accesskit();
        let delivered = Rc::new(RefCell::new(Vec::new()));
        let target = Rc::clone(&delivered);
        let lease = EguiTextCommandSurfaceHostProjectionLease::new(
            presentation_token()?,
            move |frame: KucRootEventBatchContext| {
                target
                    .borrow_mut()
                    .extend_from_slice(frame.diagnostics_list_events());
                Ok(None)
            },
        )
        .with_status_diagnostics(
            StatusDiagnosticsProjectionLease::new()
                .with_diagnostics_list(DiagnosticsList::new("Problems").item(item)),
        );
        let root = EguiTextCommandSurfaceRootFactory::new().retain_with_lease(lease)?;
        Ok(Self {
            context,
            root,
            delivered,
        })
    }

    fn frame(&mut self, events: Vec<Event>) -> TestResult<Option<accesskit::TreeUpdate>> {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0))),
            events,
            ..RawInput::default()
        };
        let mut rendered = None;
        let output = self.context.run_ui(input, |ui| {
            rendered = Some(
                egui::CentralPanel::default()
                    .show(ui, |ui| self.root.show(ui))
                    .inner,
            );
        });
        let tree = output.platform_output.accesskit_update.clone();
        output.drop_without_applying_deltas();
        rendered.ok_or("diagnostics root did not render")??;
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
