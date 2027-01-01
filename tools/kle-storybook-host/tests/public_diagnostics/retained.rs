use super::{SOURCE, TestResult, transport::RootDispatch};
use egui::{Context, Event, Pos2, RawInput, Rect, Vec2, accesskit};
use katana_language_editor_egui::KucRootBinding;
use katana_ui_core::{
    atom::TextArea,
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
        EguiTextCommandSurfacePresentation, KucRootEventBatchContext,
        StatusDiagnosticsProjectionLease, TextCommandSurfaceStyle,
    },
    molecule::{DiagnosticItem, DiagnosticsList},
    text_surface::{TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport},
};

pub(super) struct RetainedDiagnostics {
    context: Context,
    pub(super) root: KucRootBinding,
    pub(super) dispatch: RootDispatch,
}

impl RetainedDiagnostics {
    pub(super) fn new(item: DiagnosticItem) -> TestResult<Self> {
        Self::with_list(DiagnosticsList::new("Problems").item(item))
    }

    pub(super) fn with_list(list: DiagnosticsList) -> TestResult<Self> {
        Self::with_status_diagnostics(
            StatusDiagnosticsProjectionLease::new().with_diagnostics_list(list),
        )
    }

    pub(super) fn with_status_diagnostics(
        projection: StatusDiagnosticsProjectionLease,
    ) -> TestResult<Self> {
        let lease = EguiTextCommandSurfaceHostProjectionLease::new(
            presentation_token()?,
            |_: KucRootEventBatchContext| Ok(None),
        )
        .with_status_diagnostics(projection);
        Self::with_lease(lease)
    }

    pub(super) fn with_lease(lease: EguiTextCommandSurfaceHostProjectionLease) -> TestResult<Self> {
        let context = Context::default();
        context.enable_accesskit();
        Ok(Self {
            context,
            root: KucRootBinding::new(lease)
                .map_err(|error| format!("diagnostics root: {error:?}"))?,
            dispatch: RootDispatch::default(),
        })
    }

    pub(super) fn frame(
        &mut self,
        events: Vec<Event>,
    ) -> TestResult<Option<accesskit::TreeUpdate>> {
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

    pub(super) fn target(&mut self, label: &str) -> TestResult<accesskit::NodeId> {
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
