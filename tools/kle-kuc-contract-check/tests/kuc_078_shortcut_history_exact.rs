use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFactory, KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
    KucUiSelectionObservation, KucUiSelectionPhase, TextCommandSurfaceStyle,
};
use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeSearchEvent, CommandChromeToolbarPresentation,
    FloatingCommandToolbarEvent,
};
use katana_ui_core::molecule::selection::ContextMenuEvent;
use katana_ui_core::render_model::UiStateId;
use katana_ui_core::text_surface::{
    TextSurfaceEvent, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const ORIGINAL: &str = "日本語 ⭐️ alpha";
const FORMATTED: &str = "# 日本語 ⭐️ alpha";
const DOCUMENT: &str = "KUC 0.7.8 shortcut history exact";
const HEADING: &str = "Heading 1";
const UNDO: &str = "Undo";

#[test]
fn restored_selection_survives_the_next_idle_frame_without_resynchronization() -> Result<(), String>
{
    let context = egui::Context::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, ORIGINAL, true)?)
        .map_err(|error| format!("initial root: {error:?}"))?;
    acquire_pointer_selection(&context, &mut root)?;
    let snapshot = root
        .ui_selection_before_input()
        .snapshot()
        .cloned()
        .ok_or("focused selection missing")?;
    root.restore_ui_selection_once(&snapshot.restore_request())
        .map_err(|error| format!("selection restore: {error:?}"))?;
    assert_eq!(root.ui_selection_before_input().snapshot(), Some(&snapshot));
    let (settled, _) = frame(&context, &mut root, Vec::new())?;
    assert_eq!(
        settled.ui_selection_after_input().snapshot(),
        Some(&snapshot)
    );
    Ok(())
}

fn acquire_pointer_selection(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> Result<(), String> {
    let (initial, _) = frame(context, root, Vec::new())?;
    let mut next = Some(
        initial
            .interaction_locator()
            .begin_text_focus()
            .map_err(|error| format!("pointer selection: {error:?}"))?,
    );
    while let Some(mut step) = next {
        let mut input = egui::RawInput::default();
        step.apply_to_raw_input_once(&mut input)
            .map_err(|error| format!("pointer input: {error:?}"))?;
        let (closed, _) = frame(context, root, input.events)?;
        next = step
            .advance(closed.interaction_locator())
            .map_err(|error| format!("pointer continuation: {error:?}"))?;
    }
    Ok(())
}

#[test]
fn kuc_078_pointer_toolbar_undo_reports_genuine_snapshot_contract() -> Result<(), String> {
    assert!(ORIGINAL.contains('\u{fe0f}'), "fixture must contain VS16");

    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, ORIGINAL, true)?)
        .map_err(|error| format!("initial root: {error:?}"))?;
    let _ = frame(&context, &mut root, Vec::new())?;
    let (_, initial_full) = frame(&context, &mut root, Vec::new())?;

    assert!(
        root.ui_selection_before_input().snapshot().is_some(),
        "positive control: focused original snapshot missing"
    );
    report_observation(
        "positive-control BeforeInput",
        &root.ui_selection_before_input(),
    );

    let mut commands = HistoryCommands::default();
    let (_, menu_full) = show_context_menu(&context, &mut root, &initial_full)?;
    let (_, formatted_frame, _) = activate_pointer(&context, &mut root, &menu_full, HEADING)?;
    formatted_frame
        .forward_events_once(&mut commands)
        .map_err(|error| format!("heading delivery: {error:?}"))?;
    root.synchronize_with_lease(lease(2, FORMATTED, false)?)
        .map_err(|error| format!("formatted projection: {error:?}"))?;
    let (_, formatted_full) = frame(&context, &mut root, Vec::new())?;

    let (before_undo, undo_frame, _) =
        activate_pointer(&context, &mut root, &formatted_full, UNDO)?;
    undo_frame
        .forward_events_once(&mut commands)
        .map_err(|error| format!("undo delivery: {error:?}"))?;
    assert_eq!(commands.0, ["heading-1", "undo"]);

    let after_input = undo_frame.ui_selection_after_input();
    report_observation("toolbar Undo BeforeInput", &before_undo);
    report_observation("toolbar Undo AfterInput", after_input);

    assert_eq!(before_undo.phase(), KucUiSelectionPhase::BeforeInput);
    assert_eq!(after_input.phase(), KucUiSelectionPhase::AfterInput);
    assert_eq!(before_undo.frame_number(), after_input.frame_number());
    Ok(())
}

#[derive(Default)]
struct HistoryCommands(Vec<String>);

impl KucRootEventBatchForwarder for HistoryCommands {
    type Error = ();

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport.dispatch_once(self).map(|_| ()).map_err(|_| ())
    }
}

impl KucRootEventBatchDispatcher for HistoryCommands {
    type Error = ();

    fn dispatch_text_events(&mut self, _: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        events: Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        for event in events {
            if let katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent::CommandActivated {
                action_id,
            } = event
            {
                self.0.push(action_id.as_str().to_owned());
            }
        }
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        _: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        events: Vec<ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        for event in events {
            if let ContextMenuEvent::ItemSelected { command, .. } = event {
                self.0.push(command);
            }
        }
        Ok(())
    }
}

fn lease(
    revision: u64,
    body: &str,
    initial_focus: bool,
) -> Result<EguiTextCommandSurfaceHostProjectionLease, String> {
    let mut text = TextSurfacePresentation::from_props(&TextSurfaceProps::new(
        TextArea::new("Document").value(body),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 900, 600),
    ));
    text.accessibility_label = DOCUMENT.to_owned();
    text.selection_start = body.len();
    text.selection_end = 0;
    let mut presentation = EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("kuc-078-document")),
        text,
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    presentation.toolbar = Some(CommandChromeToolbarPresentation {
        actions: vec![CommandChromeAction::new("undo", UNDO)],
        groups: Vec::new(),
        display_mode: Default::default(),
        density: Default::default(),
        overflow_strategy: Default::default(),
    });
    presentation.context_menu = Some(ContextMenuPresentation {
        visible: true,
        items: vec![ContextMenuPresentationItem::action("heading-1", HEADING)],
    });
    if initial_focus {
        presentation.text.focus_request =
            Some(katana_ui_core::text_surface::TextSurfaceFocusRequest::new(
                katana_ui_core::text_surface::TextSurfaceFocusRequestToken::new("initial-focus"),
                true,
            ));
    }
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"kuc-078-shortcut-history-exact",
        presentation,
        TextCommandSurfaceStyle::standard().map_err(|error| format!("style: {error:?}"))?,
    )
    .map_err(|error| format!("presentation token: {error:?}"))?;
    Ok(EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |_| Ok(None),
    ))
}

fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> Result<(EguiTextCommandSurfaceHostRootFrame, egui::FullOutput), String> {
    let mut root_frame = None;
    context.enable_accesskit();
    let mut full = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 600.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            root_frame = Some(
                root.show(ui)
                    .map_err(|error| format!("root show: {error:?}")),
            )
        },
    );
    full.textures_delta.clear();
    Ok((
        root_frame.ok_or_else(|| "root frame missing".to_owned())??,
        full,
    ))
}

fn show_context_menu(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    full: &egui::FullOutput,
) -> Result<(EguiTextCommandSurfaceHostRootFrame, egui::FullOutput), String> {
    let document = node(full, DOCUMENT)?;
    frame(
        context,
        root,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::ShowContextMenu,
                target_node: document,
                target_tree: egui::accesskit::TreeId::ROOT,
                data: None,
            },
        )],
    )
}

fn activate_pointer(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    full: &egui::FullOutput,
    label: &str,
) -> Result<
    (
        KucUiSelectionObservation,
        EguiTextCommandSurfaceHostRootFrame,
        egui::FullOutput,
    ),
    String,
> {
    let (_, bounds) = node_with_bounds(full, label)?;
    let point = egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    );
    let _ = frame(context, root, vec![egui::Event::PointerMoved(point)])?;
    let _ = frame(context, root, vec![primary_button(point, true)])?;
    let before_input = root.ui_selection_before_input().clone();
    let (root_frame, full) = frame(context, root, vec![primary_button(point, false)])?;
    Ok((before_input, root_frame, full))
}

fn primary_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn node(full: &egui::FullOutput, label: &str) -> Result<egui::accesskit::NodeId, String> {
    Ok(node_with_bounds(full, label)?.0)
}

fn node_with_bounds(
    full: &egui::FullOutput,
    label: &str,
) -> Result<(egui::accesskit::NodeId, egui::accesskit::Rect), String> {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find(|(_, node)| node.label() == Some(label) || node.value() == Some(label))
                .map(|(id, node)| (*id, node.bounds()))
        })
        .and_then(|(id, bounds)| bounds.map(|bounds| (id, bounds)))
        .ok_or_else(|| format!("AX node missing: {label}"))
}

fn report_observation(name: &str, observation: &KucUiSelectionObservation) {
    println!(
        "{name}: phase={:?} availability={:?} snapshot={} root_frame={}",
        observation.phase(),
        observation.availability(),
        observation.snapshot().is_some(),
        observation.frame_number(),
    );
}
