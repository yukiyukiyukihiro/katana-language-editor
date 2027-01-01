use super::super::TestResult;
use egui::{Context, Pos2, RawInput, Rect, Vec2, accesskit::TreeUpdate};
use katana_ui_core::{
    atom::TextArea,
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
        EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
        EguiTextCommandSurfacePresentationToken, EguiTextCommandSurfaceRootFactory,
        TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupDescriptor,
        TabStripGroupTarget, TabStripProjection, TabStripProjectionLease, TabStripTabCapabilities,
        TabStripTabDescriptor, TabStripTabTarget, TabStripText, TextCommandSurfaceStyle,
    },
    text_surface::{TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport},
};

const WIDTH: f32 = 1280.0;
const HEIGHT: f32 = 720.0;

pub(super) fn tab_only_projection() -> TabStripProjection {
    projection()
        .tab(tab(b"pinned", "Pinned", true))
        .tab(tab(b"member", "Member", false))
        .tab(tab(b"tail", "Tail", false))
}

pub(super) fn grouped_projection() -> TabStripProjection {
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"group"),
        TabStripText::new("Group"),
    )
    .accessibility_label(TabStripText::new("Group"))
    .capabilities(TabStripGroupCapabilities::new().collapsible(true))
    .tab(tab(b"member", "Member", false));
    projection()
        .tab(tab(b"pinned", "Pinned", true))
        .group(group)
        .tab(tab(b"tail", "Tail", false))
}

pub(super) fn repeated_document_across_groups_projection() -> TabStripProjection {
    let first_group =
        group(b"first-group", "First group").tab(tab(b"document-occurrence-a", "Repeated", false));
    let empty_group = group(b"empty-group", "Empty group");
    let second_group = group(b"second-group", "Second group").tab(tab(
        b"document-occurrence-b",
        "Repeated",
        false,
    ));
    projection()
        .tab(tab(b"pinned", "Pinned", true))
        .group(first_group)
        .group(empty_group)
        .group(second_group)
        .tab(tab(b"tail", "Tail", false))
}

fn group(target: &[u8], label: &str) -> TabStripGroupDescriptor {
    TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(target),
        TabStripText::new(label),
    )
    .accessibility_label(TabStripText::new(label))
    .capabilities(TabStripGroupCapabilities::new().collapsible(true))
}

fn tab(target: &[u8], label: &str, pinned: bool) -> TabStripTabDescriptor {
    TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(target),
        TabStripText::new(label),
    )
    .accessibility_label(TabStripText::new(label))
    .capabilities(
        TabStripTabCapabilities::new()
            .pinned(pinned)
            .selectable(true),
    )
}

fn projection() -> TabStripProjection {
    TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"root-order"))
}

pub(super) fn render(projection: TabStripProjection) -> TestResult<TreeUpdate> {
    let root = retained_root(projection)?;
    render_retained_root(root)
}

fn retained_root(projection: TabStripProjection) -> TestResult<EguiTextCommandSurfaceHostRoot> {
    let token = presentation_token()?;
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(token, |_context| Ok(None))
        .with_tab_strip(TabStripProjectionLease::new(projection));
    Ok(EguiTextCommandSurfaceRootFactory::new().retain_with_lease(lease)?)
}

fn presentation_token() -> TestResult<EguiTextCommandSurfacePresentationToken> {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("root-order-text")
            .value("")
            .readonly(true)
            .disabled(true),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 1200, 120),
    ));
    Ok(EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"public-root-order-fixture",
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

fn render_retained_root(mut root: EguiTextCommandSurfaceHostRoot) -> TestResult<TreeUpdate> {
    let context = Context::default();
    context.enable_accesskit();
    let mut frame = None;
    let output = context.run_ui(input(), |ui| {
        frame = Some(
            egui::CentralPanel::default()
                .show(ui, |ui| root.show(ui))
                .inner,
        );
    });
    let update = output.platform_output.accesskit_update.clone();
    output.drop_without_applying_deltas();
    frame.ok_or("public root did not render")??;
    Ok(update.ok_or("missing AccessKit")?)
}

fn input() -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT))),
        ..Default::default()
    }
}
