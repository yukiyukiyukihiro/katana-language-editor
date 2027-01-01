use crate::{KucRootBinding, UnforwardedKucFrame};
use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootEventTransport, KucGlobalAction,
    KucGlobalActionEvent, KucGlobalActionTarget, KucGlobalActionsProjection, KucGlobalShortcut,
    KucRootEventBatchContext, KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
    TextCommandSurfaceStyle,
};
use katana_ui_core::text_surface::{
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const VIEWPORT_WIDTH: u32 = 800;
const VIEWPORT_HEIGHT: u32 = 480;

pub(super) fn target() -> KucGlobalActionTarget {
    KucGlobalActionTarget::from_opaque_bytes(b"target")
}

fn presentation() -> EguiTextCommandSurfacePresentation {
    let props = TextSurfaceProps::new(
        TextArea::new("editable"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    );
    EguiTextCommandSurfacePresentation {
        text_state_id: Some(katana_ui_core::render_model::UiStateId::new(
            "deferred-test",
        )),
        text: TextSurfacePresentation::from_props(&props),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    }
}

pub(super) fn lease(revision: u64) -> Result<EguiTextCommandSurfaceHostProjectionLease, String> {
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"deferred-test",
        presentation(),
        TextCommandSurfaceStyle::standard().map_err(|e| format!("style: {e:?}"))?,
    )
    .map_err(|e| format!("token: {e:?}"))?;
    Ok(
        EguiTextCommandSurfaceHostProjectionLease::new(token, |_: KucRootEventBatchContext| {
            Ok::<_, katana_ui_core::egui::text_command_surface::KucOpaqueHostEffectError>(None)
        })
        .with_global_actions(global_projection()),
    )
}

fn global_projection() -> KucGlobalActionsProjection {
    let action = KucGlobalAction::new(
        target(),
        "Action",
        KucGlobalShortcut::new(
            egui::Key::F,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        ),
    );
    KucGlobalActionsProjection::new("Actions").action(action)
}

pub(super) fn key() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
    }
}

pub(super) fn input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(VIEWPORT_WIDTH as f32, VIEWPORT_HEIGHT as f32),
        )),
        events,
        ..Default::default()
    }
}

pub(super) fn run<T>(
    context: &egui::Context,
    events: Vec<egui::Event>,
    mut draw: impl FnMut(&mut egui::Ui) -> Result<T, String>,
) -> Result<(Vec<T>, egui::FullOutput), String> {
    let mut passes = Vec::new();
    let output = context.run_ui(input(events), |ui| {
        egui::CentralPanel::default().show(ui, |ui| passes.push(draw(ui)));
    });
    if passes.len() != output.platform_output.num_completed_passes || passes.is_empty() {
        let error = format!(
            "pass count: {} vs {}",
            passes.len(),
            output.platform_output.num_completed_passes
        );
        output.drop_without_applying_deltas();
        return Err(error);
    }
    match passes.into_iter().collect::<Result<Vec<_>, _>>() {
        Ok(frames) => Ok((frames, output)),
        Err(error) => {
            output.drop_without_applying_deltas();
            Err(error)
        }
    }
}

pub(super) fn draw_output(
    context: &egui::Context,
    root: &mut KucRootBinding,
    events: Vec<egui::Event>,
) -> Result<(Vec<UnforwardedKucFrame>, egui::FullOutput), String> {
    run(context, events, |ui| {
        root.show_current_unforwarded(ui)
            .map_err(|e| format!("frame: {e:?}"))
    })
}

pub(super) fn draw(
    context: &egui::Context,
    root: &mut KucRootBinding,
    events: Vec<egui::Event>,
) -> Result<UnforwardedKucFrame, String> {
    let (mut frames, output) = draw_output(context, root, events)?;
    output.drop_without_applying_deltas();
    frames.pop().ok_or_else(|| "missing frame".to_owned())
}

#[derive(Default)]
pub struct Forwarder(pub Option<EguiTextCommandSurfaceRootEventTransport>);
impl KucRootEventBatchForwarder for Forwarder {
    type Error = ();
    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), ()> {
        self.0 = Some(transport);
        Ok(())
    }
}

#[derive(Default)]
pub struct Dispatcher {
    pub global: Vec<KucGlobalActionTarget>,
}
impl KucRootEventBatchDispatcher for Dispatcher {
    type Error = ();
    fn dispatch_global_action_events(
        &mut self,
        events: Vec<KucGlobalActionEvent>,
    ) -> Result<(), ()> {
        self.global
            .extend(events.into_iter().map(|event| event.target()));
        Ok(())
    }
    fn dispatch_text_events(
        &mut self,
        _: Vec<katana_ui_core::text_surface::TextSurfaceEvent>,
    ) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_toolbar_events(
        &mut self,
        _: Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
    ) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_floating_events(
        &mut self,
        _: Vec<katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent>,
    ) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_search_events(
        &mut self,
        _: Vec<katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent>,
    ) -> Result<(), ()> {
        Ok(())
    }
    fn dispatch_context_menu_events(
        &mut self,
        _: Vec<katana_ui_core::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), ()> {
        Ok(())
    }
}
