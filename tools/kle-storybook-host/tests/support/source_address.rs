use super::{ADDRESS, FIELD, OPEN, RootDispatch, TestResult};
use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2, accesskit};
use katana_language_editor_egui::KucRootBinding;
use katana_ui_core::{
    atom::TextArea,
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
        EguiTextCommandSurfacePresentation, KucRootEventBatchContext, SourceAddressProjectionLease,
        SourceAddressSubmissionPort, SourceAddressSubmissionPortError, TextCommandSurfaceStyle,
    },
    molecule::structured::source_address_strip::{
        SourceAddressPresentation, SourceAddressStrip, SourceAddressSubmission,
    },
    text_surface::{TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport},
};
use std::{cell::RefCell, fs, path::PathBuf, rc::Rc};

struct HostFilePort {
    path: PathBuf,
    loaded: Rc<RefCell<Vec<String>>>,
}

impl SourceAddressSubmissionPort for HostFilePort {
    fn forward_submission(
        &mut self,
        submission: SourceAddressSubmission,
    ) -> Result<(), SourceAddressSubmissionPortError> {
        if submission.into_draft() != ADDRESS {
            return Err(SourceAddressSubmissionPortError::Rejected);
        }
        let content = fs::read_to_string(&self.path)
            .map_err(|_| SourceAddressSubmissionPortError::Rejected)?;
        self.loaded.borrow_mut().push(content);
        Ok(())
    }
}

pub(super) struct SourceAddressDriver {
    context: Context,
    root: KucRootBinding,
    dispatch: RootDispatch,
}

impl SourceAddressDriver {
    pub(super) fn new(path: PathBuf, loaded: Rc<RefCell<Vec<String>>>) -> TestResult<Self> {
        let port = HostFilePort { path, loaded };
        let context = Context::default();
        context.enable_accesskit();
        let root = KucRootBinding::new(lease(port)?)
            .map_err(|error| format!("source address root: {error:?}"))?;
        Ok(Self {
            context,
            root,
            dispatch: RootDispatch::default(),
        })
    }

    pub(super) fn type_source_address(&mut self) -> TestResult<accesskit::NodeId> {
        let initial = self.frame(Vec::new())?.ok_or("no initial AccessKit tree")?;
        let (_, field) = target(&initial, FIELD)?;
        let bounds = field.bounds().ok_or("source address has no bounds")?;
        let position = Pos2::new(
            ((bounds.x0 + bounds.x1) / 2.0) as f32,
            ((bounds.y0 + bounds.y1) / 2.0) as f32,
        );
        let (id, button) = target(&initial, OPEN)?;
        assert!(button.supports_action(accesskit::Action::Click));
        self.frame(vec![Event::PointerMoved(position), pointer(position, true)])?;
        self.frame(vec![pointer(position, false)])?;
        self.frame(vec![Event::Text(ADDRESS.to_owned())])?;
        Ok(id)
    }

    pub(super) fn open_source_address(&mut self, target_node: accesskit::NodeId) -> TestResult {
        self.frame(vec![Event::AccessKitActionRequest(
            accesskit::ActionRequest {
                action: accesskit::Action::Click,
                target_node,
                target_tree: accesskit::TreeId::ROOT,
                data: None,
            },
        )])?;
        Ok(())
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
        let mut last = None;
        let mut output = self.context.run_ui(input, |ui| {
            last = Some(
                egui::CentralPanel::default()
                    .show(ui, |ui| self.root.show_current_unforwarded(ui))
                    .inner,
            );
        });
        let tree = output.platform_output.accesskit_update.take();
        output.drop_without_applying_deltas();
        let pending = last
            .ok_or("no source address frame")?
            .map_err(|error| format!("source address render: {error:?}"))?;
        let (_, receipt) = self
            .root
            .forward_unforwarded(pending, &mut self.dispatch)
            .map_err(|error| format!("source address forward: {error:?}"))?;
        assert!(receipt.consumed_once());
        Ok(tree)
    }
}

fn pointer(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::default(),
    }
}

fn target<'a>(
    tree: &'a accesskit::TreeUpdate,
    label: &str,
) -> TestResult<(accesskit::NodeId, &'a accesskit::Node)> {
    let matching = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(label))
        .collect::<Vec<_>>();
    let [(id, node)] = matching.as_slice() else {
        return Err(format!("expected one {label} node, found {}", matching.len()).into());
    };
    assert!(!node.is_hidden());
    Ok((*id, node))
}

fn lease(port: HostFilePort) -> TestResult<EguiTextCommandSurfaceHostProjectionLease> {
    let body = TextSurfaceProps::new(
        TextArea::new("source-address-probe-document")
            .readonly(true)
            .disabled(true),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 1200, 120),
    );
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(&body),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"source-address-probe-root",
        presentation,
        TextCommandSurfaceStyle::standard()?,
    )?;
    let strip = SourceAddressStrip::new(SourceAddressPresentation::new(
        "Source",
        "Open local source",
        FIELD,
    ));
    Ok(
        EguiTextCommandSurfaceHostProjectionLease::new(token, |_: KucRootEventBatchContext| {
            Ok(None)
        })
        .with_source_address(SourceAddressProjectionLease::new(strip).with_submission_port(port)),
    )
}
