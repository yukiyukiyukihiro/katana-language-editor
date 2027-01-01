use super::TestResult;
use egui::{
    Context, Pos2, RawInput, Rect, Vec2,
    accesskit::{Action, Node, TreeUpdate},
};
use katana_ui_core::{
    atom::TextArea,
    egui::{
        status_bar::EguiStatusBarAdapter,
        text_command_surface::{
            EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
            EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootFactory,
            StatusDiagnosticsProjectionLease, TextCommandSurfaceStyle,
        },
    },
    molecule::{StatusBar, StatusBarMode, StatusBarSegment},
    text_surface::{TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport},
};

const WIDTH: f32 = 1280.0;
const HEIGHT: f32 = 720.0;
const STATUS_LABEL: &str = "Status message: probe rejected";

#[test]
fn public_status_adapter_passive_ax() -> TestResult {
    assert_adapter_status(false)
}

#[test]
fn public_status_adapter_interactive_ax() -> TestResult {
    assert_adapter_status(true)
}

#[test]
fn public_full_text_root_passive_ax() -> TestResult {
    assert_root_status(false)
}

#[test]
fn public_full_text_root_interactive_ax() -> TestResult {
    assert_root_status(true)
}

fn assert_adapter_status(interactive: bool) -> TestResult {
    let context = Context::default();
    context.enable_accesskit();
    let mut adapter = EguiStatusBarAdapter::new("public-status-adapter")?;
    let mut status = status_bar(interactive);
    let (update, raster_count) = render_adapter(&context, &mut adapter, &mut status)?;
    assert!(raster_count > 0, "status segment was not painted");
    assert_status_node(&update, interactive)
}

fn render_adapter(
    context: &Context,
    adapter: &mut EguiStatusBarAdapter,
    status: &mut StatusBar,
) -> TestResult<(TreeUpdate, usize)> {
    let mut render_result = None;
    let output = context.run_ui(input(), |ui| {
        render_result = Some(
            egui::CentralPanel::default()
                .show(ui, |ui| adapter.show(ui, status))
                .inner,
        );
    });
    let update = output.platform_output.accesskit_update.clone();
    let raster_count = adapter.raster_evidence().len();
    output.drop_without_applying_deltas();
    render_result.ok_or("status adapter did not render")??;
    Ok((update.ok_or("missing AccessKit update")?, raster_count))
}

fn assert_root_status(interactive: bool) -> TestResult {
    let root = retained_status_root(interactive)?;
    let update = render_root(root)?;
    assert_status_node(&update, interactive)
}

fn retained_status_root(
    interactive: bool,
) -> TestResult<katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot> {
    let token = status_root_token()?;
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(token, |_context| Ok(None))
        .with_status_diagnostics(
            StatusDiagnosticsProjectionLease::new().with_status_bar(status_bar(interactive)),
        );
    Ok(EguiTextCommandSurfaceRootFactory::new().retain_with_lease(lease)?)
}

fn status_root_token()
-> TestResult<katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePresentationToken> {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("public-status-root-text")
            .value("")
            .readonly(true)
            .disabled(true),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 1200, 120),
    ));
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"public-status-root",
        EguiTextCommandSurfacePresentation {
            text_state_id: None,
            text: TextSurfacePresentation::from_props(text.props()),
            toolbar: None,
            floating: None,
            search: None,
            context_menu: None,
        },
        TextCommandSurfaceStyle::standard()?,
    )?;
    Ok(token)
}

fn render_root(
    mut root: katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
) -> TestResult<TreeUpdate> {
    let context = Context::default();
    context.enable_accesskit();
    let mut rendered = None;
    let output = context.run_ui(input(), |ui| {
        rendered = Some(
            egui::CentralPanel::default()
                .show(ui, |ui| root.show(ui))
                .inner,
        );
    });
    let update = output.platform_output.accesskit_update.clone();
    output.drop_without_applying_deltas();
    rendered.ok_or("full text root did not render")??;
    Ok(update.ok_or("missing AccessKit update")?)
}

fn status_bar(interactive: bool) -> StatusBar {
    StatusBar::new("Status")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("message", "probe rejected")
                .accessibility_label(STATUS_LABEL)
                .interactive(interactive),
        )
}

fn assert_status_node(update: &TreeUpdate, interactive: bool) -> TestResult {
    let node = status_node(update)?;
    assert!(!node.is_hidden(), "status AX node is hidden");
    assert_status_bounds(node.bounds().ok_or("status AX node has no bounds")?)?;
    assert_status_click(node, interactive)
}

fn status_node(update: &TreeUpdate) -> TestResult<&Node> {
    let matches: Vec<&Node> = update
        .nodes
        .iter()
        .filter_map(|(_, node)| (node.label() == Some(STATUS_LABEL)).then_some(node))
        .collect();
    assert_eq!(matches.len(), 1, "expected exactly one status AX label");
    Ok(matches[0])
}

fn assert_status_bounds(bounds: egui::accesskit::Rect) -> TestResult {
    assert!(
        [bounds.x0, bounds.y0, bounds.x1, bounds.y1]
            .into_iter()
            .all(f64::is_finite),
        "status bounds are not finite"
    );
    assert!(
        bounds.x0 < bounds.x1 && bounds.y0 < bounds.y1,
        "empty status bounds"
    );
    assert!(
        bounds.x0 >= 0.0
            && bounds.y0 >= 0.0
            && bounds.x1 <= f64::from(WIDTH)
            && bounds.y1 <= f64::from(HEIGHT),
        "status bounds are outside the screen"
    );
    Ok(())
}

fn assert_status_click(node: &Node, interactive: bool) -> TestResult {
    assert_eq!(
        node.supports_action(Action::Click),
        interactive,
        "status Click capability differs from its interaction setting"
    );
    Ok(())
}

fn input() -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT))),
        ..Default::default()
    }
}
