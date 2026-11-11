use super::support::render_frame;
use katana_language_editor::HostProjectionProvider;
use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, KucInteractionActionClass, KucInteractionSelector,
    KucOpaqueClickContinuation,
};

pub(super) fn click_floating_action<Provider>(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
    action_id: &str,
) -> Result<(), String>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Provider::Error: std::fmt::Debug,
{
    click_action_with_renderer(
        action_id,
        KucInteractionActionClass::FloatingToolbar,
        |input| render_frame(context, editor, input),
    )
    .map(|_| ())
}

pub(super) fn click_toolbar_action<Provider>(
    context: &egui::Context,
    editor: &mut EguiTextCommandSurfaceEditor<Provider>,
    action_id: &str,
) -> Result<(), String>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    Provider::Error: std::fmt::Debug,
{
    click_action_with_renderer(action_id, KucInteractionActionClass::Toolbar, |input| {
        render_frame(context, editor, input)
    })
    .map(|_| ())
}

pub(super) fn click_action_with_renderer<Renderer>(
    action_id: &str,
    action_class: KucInteractionActionClass,
    mut renderer: Renderer,
) -> Result<katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame, String>
where
    Renderer: FnMut(
        egui::RawInput,
    ) -> Result<
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
        String,
    >,
{
    let frame = renderer(egui::RawInput::default())?;
    let continuation = frame
        .interaction_locator()
        .begin_click(KucInteractionSelector::new(action_id, action_class))
        .map_err(|error| format!("action locator: {error:?}"))?;
    continue_click(continuation, &mut renderer)
}

fn continue_click<Renderer>(
    mut continuation: KucOpaqueClickContinuation,
    renderer: &mut Renderer,
) -> Result<katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame, String>
where
    Renderer: FnMut(
        egui::RawInput,
    ) -> Result<
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
        String,
    >,
{
    loop {
        let mut input = egui::RawInput::default();
        continuation
            .apply_to_raw_input_once(&mut input)
            .map_err(|error| format!("action input: {error:?}"))?;
        let next_frame = renderer(input)?;
        let Some(next) = continuation
            .advance(next_frame.interaction_locator())
            .map_err(|error| format!("action advance: {error:?}"))?
        else {
            return Ok(next_frame);
        };
        continuation = next;
    }
}
