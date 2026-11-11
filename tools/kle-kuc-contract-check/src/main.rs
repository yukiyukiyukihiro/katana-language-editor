mod line_contract;

use egui::{Context, RawInput};
use katana_ui_core::atom::{TextArea, TextAreaAction, TextAreaSelection};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurface, EguiTextCommandSurfaceRoot, KucInteractionActionClass,
    KucInteractionLocatorError, KucInteractionSelector, TextCommandSurfaceStyle,
};
use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeToolbar, FloatingCommandToolbarVisibility,
};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAction, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
    TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};
use std::error::Error;

const WIDTH: f32 = 320.0;
const HEIGHT: f32 = 120.0;
const SELECTION_CONTROL_END: usize = 5;
const FLOATING_ACTION: &str = "toolbar.heading1";
const TEXT: &str = "heading probe";

fn main() -> Result<(), Box<dyn Error>> {
    let line_contract = line_contract::LineContract::run();
    let style = TextCommandSurfaceStyle::standard()?;
    let collapsed = verify_caret_case(&style, true);
    let unfocused = verify_caret_case(&style, false);
    let selection = verify_selection_case(&style);
    report_caret_result("COLLAPSED-CARET CASE", &collapsed);
    report_caret_result("UNFOCUSED-CARET CONTROL", &unfocused);
    report_caret_result("NONEMPTY-SELECTION CONTROL", &selection);
    if line_contract.is_err()
        || !matches!(collapsed, Ok(true))
        || !matches!(unfocused, Ok(false))
        || !matches!(selection, Ok(true))
    {
        return Err("one or more KUC contract checks failed".into());
    }
    Ok(())
}

fn report_caret_result(name: &str, result: &Result<bool, Box<dyn Error>>) {
    let status = match result {
        Ok(true) => "POSITIVE: floating action available",
        Ok(false) => "NEGATIVE: floating action absent",
        Err(error) => {
            println!("{name} ERROR: {error}");
            "ERROR: floating action check failed"
        }
    };
    println!("{name}: {status}");
}

fn verify_caret_case(
    style: &TextCommandSurfaceStyle,
    focused: bool,
) -> Result<bool, Box<dyn Error>> {
    let mut text = text_surface();
    if focused {
        request_caret_focus(&mut text);
    }
    let mut root = root_for_case(
        text,
        FloatingCommandToolbarVisibility::VisibleAtCaret,
        if focused {
            "focused-caret"
        } else {
            "unfocused-caret"
        },
    )?;
    let context = Context::default();
    context.enable_accesskit();
    let mut frame = run_frame(&context, &mut root, RawInput::default(), style)?;
    if focused {
        for _ in 0..2 {
            frame = run_frame(&context, &mut root, RawInput::default(), style)?;
        }
    }
    floating_action_available(&frame)
}

fn request_caret_focus(text: &mut TextSurface) {
    let mut presentation = TextSurfacePresentation::from_props(text.props());
    presentation.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("caret-contract-focus"),
        true,
    ));
    let _ = text.synchronize_presentation(presentation);
}

fn verify_selection_case(style: &TextCommandSurfaceStyle) -> Result<bool, Box<dyn Error>> {
    let mut text = text_surface();
    let _ = text.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection {
            start: 0,
            end: SELECTION_CONTROL_END,
        },
    )));
    let mut root = root_for_case(
        text,
        FloatingCommandToolbarVisibility::Visible,
        "nonempty-selection",
    )?;
    let context = Context::default();
    context.enable_accesskit();
    let frame = run_frame(&context, &mut root, RawInput::default(), style)?;
    floating_action_available(&frame)
}

fn text_surface() -> TextSurface {
    let props = TextSurfaceProps::new(
        TextArea::new("contract-text").value(TEXT),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, WIDTH as u32, HEIGHT as u32),
    );
    TextSurface::new(props)
}

fn root_for_case(
    text: TextSurface,
    visibility: FloatingCommandToolbarVisibility,
    identity: &str,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn Error>> {
    let surface = EguiTextCommandSurface::new(text).with_floating_toolbar(
        CommandChromeToolbar::new().action(CommandChromeAction::new(FLOATING_ACTION, "Heading 1")),
        visibility,
    );
    Ok(EguiTextCommandSurfaceRoot::with_identity(
        identity, surface,
    )?)
}

fn floating_action_available(
    frame: &katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
) -> Result<bool, Box<dyn Error>> {
    let selector =
        KucInteractionSelector::new(FLOATING_ACTION, KucInteractionActionClass::FloatingToolbar);
    match frame.interaction_locator().request(selector) {
        Ok(_) => Ok(true),
        Err(KucInteractionLocatorError::Missing | KucInteractionLocatorError::Hidden) => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn run_frame(
    context: &Context,
    root: &mut EguiTextCommandSurfaceRoot,
    input: RawInput,
    style: &TextCommandSurfaceStyle,
) -> Result<
    katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
    Box<dyn Error>,
> {
    let mut input = input;
    input.screen_rect = Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::Vec2::new(WIDTH, HEIGHT),
    ));
    let mut result = None;
    let mut output = context.run_ui(input, |ui| {
        result = Some(root.show(ui, style));
    });
    output.textures_delta.clear();
    result
        .ok_or("KUC root frame was not produced")?
        .map_err(Into::into)
}
