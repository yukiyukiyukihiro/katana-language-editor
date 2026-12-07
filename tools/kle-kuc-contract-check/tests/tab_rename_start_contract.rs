//! Diagnostic only: compare initial inline-rename start delivery with and without
//! the retained root receiving a stable same-group lease on every frame.

use std::sync::{Arc, Mutex};

use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, TabStripCorrelation, TabStripGroupCapabilities,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripInlineRenameStarted, TabStripProjection, TabStripProjectionLease, TabStripProposal,
    TabStripProposalPort, TabStripProposalPortError, TabStripRenamePolicy, TabStripText,
    TextCommandSurfaceStyle,
};
use katana_ui_core::render_model::{UiStateId, UiTextSpan};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const VIEWPORT: egui::Vec2 = egui::Vec2::new(1280.0, 720.0);
const GROUP_ID: &[u8] = b"g";
const CORRELATION: &[u8] = b"tab-rename-start-diagnostic";
const FRAME_COUNT: usize = 8;

type StartEvent = (TabStripGroupTarget, TabStripCorrelation);
type StartTrace = Arc<Mutex<Vec<StartEvent>>>;

#[derive(Clone, Default)]
struct RecordingTabStripProposalPort {
    starts: StartTrace,
}

impl TabStripProposalPort for RecordingTabStripProposalPort {
    fn inline_rename_started(
        &mut self,
        receipt: TabStripInlineRenameStarted,
    ) -> Result<(), TabStripProposalPortError> {
        let Ok(mut starts) = self.starts.lock() else {
            return Err(TabStripProposalPortError::Rejected);
        };
        starts.push((receipt.group(), receipt.correlation()));
        Ok(())
    }

    fn forward_proposal(
        &mut self,
        _proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        Ok(())
    }
}

#[test]
fn diagnostic_initial_rename_start_without_per_frame_re_lease() -> Result<(), String> {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, Arc::clone(&starts))?)
        .map_err(|error| format!("retain diagnostic lease: {error:?}"))?;

    let initial = frame(&context, &mut root)?;
    assert_focused_editor(&initial)?;
    for _ in 1..FRAME_COUNT {
        frame(&context, &mut root)?;
    }

    assert_one_initial_start(&starts)
}

#[test]
fn diagnostic_initial_rename_start_with_stable_per_frame_re_lease() -> Result<(), String> {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, Arc::clone(&starts))?)
        .map_err(|error| format!("retain diagnostic lease: {error:?}"))?;

    for frame_number in 0..FRAME_COUNT {
        if frame_number != 0 {
            root.synchronize_with_lease(lease(frame_number as u64 + 1, Arc::clone(&starts))?)
                .map_err(|error| format!("synchronize diagnostic lease: {error:?}"))?;
        }
        let output = frame(&context, &mut root)?;
        if frame_number == 0 {
            assert_focused_editor(&output)?;
        }
    }

    assert_one_initial_start(&starts)
}

fn assert_one_initial_start(starts: &StartTrace) -> Result<(), String> {
    let starts = starts
        .lock()
        .map_err(|_| "diagnostic recording port is poisoned".to_owned())?;
    assert_eq!(starts.len(), 1, "diagnostic start trace: {starts:?}");
    assert_eq!(
        starts[0].0,
        TabStripGroupTarget::from_opaque_bytes(GROUP_ID)
    );
    assert_eq!(
        starts[0].1,
        TabStripCorrelation::from_opaque_bytes(CORRELATION)
    );
    Ok(())
}

fn lease(
    revision: u64,
    starts: StartTrace,
) -> Result<EguiTextCommandSurfaceHostProjectionLease, String> {
    let surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("tab-rename-start-diagnostic").value("editor"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, VIEWPORT.x as u32, VIEWPORT.y as u32),
    ));
    let text = TextSurfacePresentation::from_props(surface.props());
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: Some(UiStateId::new("tab-rename-start-diagnostic-editor")),
        text,
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"tab-rename-start-diagnostic-host",
        presentation,
        TextCommandSurfaceStyle::standard().map_err(|error| format!("style: {error:?}"))?,
    )
    .map_err(|error| format!("presentation token: {error:?}"))?;
    let port = RecordingTabStripProposalPort { starts };
    Ok(
        EguiTextCommandSurfaceHostProjectionLease::new(token, |_| Ok(None)).with_tab_strip(
            TabStripProjectionLease::new(projection(revision)).with_proposal_port(port),
        ),
    )
}

fn projection(revision: u64) -> TabStripProjection {
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(CORRELATION),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(GROUP_ID),
            TabStripText::new("Group"),
        )
        .capabilities(TabStripGroupCapabilities::new().renamable(true))
        .popup(
            TabStripGroupPopupPresentation::new()
                .rename_placeholder(TabStripText::new("Group name"))
                .request_inline_rename(true)
                .rename_policy(TabStripRenamePolicy::OnChange),
        ),
    )
}

fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> Result<egui::FullOutput, String> {
    let mut shown = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            ..egui::RawInput::default()
        },
        |ui| shown = Some(root.show(ui)),
    );
    output.textures_delta.clear();
    shown
        .ok_or_else(|| "diagnostic frame did not invoke the root".to_owned())?
        .map_err(|error| format!("diagnostic root frame: {error:?}"))?;
    Ok(output)
}

fn assert_focused_editor(output: &egui::FullOutput) -> Result<(), String> {
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or_else(|| "diagnostic frame did not produce AccessKit output".to_owned())?;
    let focused = update
        .nodes
        .iter()
        .find(|(id, _)| *id == update.focus)
        .map(|(_, node)| node);
    if focused.is_some_and(|node| {
        node.role() == egui::accesskit::Role::TextInput && node.label() == Some("Group name")
    }) {
        Ok(())
    } else {
        Err("diagnostic frame did not focus the editor AX node".to_owned())
    }
}
