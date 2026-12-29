use egui::{Context, Event, Key, Modifiers, RawInput, Rect, Vec2};
use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, KucOrderedHistoryDelivery, KucOrderedHistoryPort,
    KucOrderedHistoryPortError, KucOrderedHistoryRequest, TextCommandSurfaceStyle,
};
use katana_ui_core::render_model::UiStateId;
use katana_ui_core::text_surface::{
    TextSurfaceFocusRequest, TextSurfaceFocusRequestToken, TextSurfaceHistoryOperation,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};
use std::cell::RefCell;
use std::rc::Rc;

#[path = "ordered_history_prefix_contract/boundary.rs"]
mod boundary;

const VIEWPORT: Vec2 = Vec2::new(320.0, 180.0);
const INITIAL: &str = "base";
const SUFFIX: &str = "!";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RequestRecord {
    operation: TextSurfaceHistoryOperation,
    delivery: KucOrderedHistoryDelivery,
}

type Requests = Rc<RefCell<Vec<RequestRecord>>>;

struct KucOrderedHistoryPortRecorder {
    requests: Requests,
}

impl KucOrderedHistoryPort for KucOrderedHistoryPortRecorder {
    fn resolve(
        &mut self,
        request: KucOrderedHistoryRequest,
    ) -> Result<
        Option<katana_ui_core::egui::text_command_surface::KucOrderedHistoryResponse>,
        KucOrderedHistoryPortError,
    > {
        self.requests.borrow_mut().push(RequestRecord {
            operation: request.operation(),
            delivery: request.delivery(),
        });
        Ok(None)
    }
}

#[derive(Debug)]
struct ScenarioObservation {
    text: String,
    request: RequestRecord,
}

#[test]
fn prefix_text_distinguishes_kle_usage_from_the_kuc_history_api_gap() -> Result<(), String> {
    let [ascii, greek] = [run_scenario("b")?, run_scenario("β")?];
    assert_eq!(ascii.text, "b!base");
    assert_eq!(greek.text, "β!base");
    assert_eq!(ascii.request.operation, TextSurfaceHistoryOperation::Undo);
    assert_eq!(ascii.request, greek.request);
    assert_eq!(ascii.request.delivery.event_index(), 1);
    Ok(())
}

fn run_scenario(prefix: &str) -> Result<ScenarioObservation, String> {
    let context = Context::default();
    context.enable_accesskit();
    let requests = Rc::new(RefCell::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection_lease(1, None)?)
        .map_err(|error| format!("initial root: {error:?}"))?;
    frame(&context, &mut root, Vec::new())?;
    frame(&context, &mut root, Vec::new())?;
    root.synchronize_with_lease(projection_lease(2, Some(Rc::clone(&requests)))?)
        .map_err(|error| format!("history lease: {error:?}"))?;

    let full = frame(
        &context,
        &mut root,
        vec![
            Event::Text(prefix.to_owned()),
            primary_z(),
            Event::Text(SUFFIX.to_owned()),
        ],
    )?;
    let text = accesskit_text(&full)?;
    let requests = requests.borrow();
    let [request] = requests.as_slice() else {
        return Err(format!(
            "expected one ordered history request: {requests:?}"
        ));
    };
    Ok(ScenarioObservation {
        text,
        request: *request,
    })
}

fn projection_lease(
    revision: u64,
    requests: Option<Requests>,
) -> Result<EguiTextCommandSurfaceHostProjectionLease, String> {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"kle-ordered-history-prefix-contract",
        presentation(),
        TextCommandSurfaceStyle::standard().map_err(|error| format!("style: {error:?}"))?,
    )
    .map_err(|error| format!("presentation token: {error:?}"))?;
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(token, |_| Ok(None));
    Ok(match requests {
        Some(requests) => {
            lease.with_ordered_history_port(Box::new(KucOrderedHistoryPortRecorder { requests }))
        }
        None => lease,
    })
}

fn presentation() -> EguiTextCommandSurfacePresentation {
    let mut text = TextSurfacePresentation::from_props(&TextSurfaceProps::new(
        TextArea::new("Document").value(INITIAL),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, VIEWPORT.x as u32, VIEWPORT.y as u32),
    ));
    text.accessibility_label = "KLE ordered history prefix".to_owned();
    text.selection_start = 0;
    text.selection_end = 0;
    text.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("ordered-history-prefix-focus"),
        true,
    ));
    EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("ordered-history-prefix-document")),
        text,
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    }
}

fn primary_z() -> Event {
    Event::Key {
        key: Key::Z,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers {
            command: true,
            ..Modifiers::NONE
        },
    }
}

fn frame(
    context: &Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<Event>,
) -> Result<egui::FullOutput, String> {
    let mut shown = None;
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            events,
            ..RawInput::default()
        },
        |ui| shown = Some(root.show(ui)),
    );
    output.textures_delta.clear();
    shown
        .ok_or_else(|| "KUC root frame missing".to_owned())?
        .map_err(|error| format!("KUC root frame: {error:?}"))?;
    Ok(output)
}

fn accesskit_text(full: &egui::FullOutput) -> Result<String, String> {
    full.platform_output
        .accesskit_update
        .as_ref()
        .ok_or_else(|| "AccessKit update missing".to_owned())?
        .nodes
        .iter()
        .find_map(|(_, node)| {
            matches!(
                node.role(),
                egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput
            )
            .then(|| node.value().map(str::to_owned))
            .flatten()
        })
        .ok_or_else(|| "text input value missing from AccessKit".to_owned())
}
